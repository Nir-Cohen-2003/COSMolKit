"""Prepare and verify a local DSSTox MSReady audit snapshot.

Install in the pinned reference environment, from the repository root:
  uv sync --group dev
  uv pip install --python .venv/bin/python polars==2.2.0 fastexcel==0.21.0
  .venv/bin/python parity-tests/tools/dsstox_msready.py prepare data/DSSTox_dump /path/to/new-snapshot
  .venv/bin/python parity-tests/tools/dsstox_msready.py verify /path/to/new-snapshot
The source workbooks' release identity and redistribution terms are unknown.
"""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import sys
import tempfile

import prepare as reference_prepare  # Configures the pinned numerical backend before NumPy can load.
import polars as pl
import fastexcel
from rdkit import Chem, rdBase, RDLogger
from rdkit.Chem import inchi

RDLogger.DisableLog('rdApp.*')
ROOT = Path(__file__).resolve().parents[2]
SCHEMA = 'dsstox-msready-snapshot-v1'
FIELDS = ['DTXSID', 'SMILES', 'MS_READY_SMILES', 'INCHIKEY']
HEADERS = ['DTXSID', 'PREFERRED_NAME', 'CASRN', 'INCHIKEY', 'IUPAC_NAME', 'SMILES',
           'MOLECULAR_FORMULA', 'AVERAGE_MASS', 'MONOISOTOPIC_MASS',
           'QSAR_READY_SMILES', 'MS_READY_SMILES', 'IDENTIFIER']
# Metals are atomic numbers 3,4,11-13,19-32,37-51,55-84,87-116,
# excluding metalloids B, Si, Ge, As, Sb, Te and Po; those are nonmetals
# for this operational audit profile. No-carbon compounds are excluded;
# carbon-only CO2 and carbonates remain eligible unless a metal is present.
METALS = set([3,4,11,12,13,19,20,21,22,23,24,25,26,27,28,29,30,31,
              37,38,39,40,41,42,43,44,45,46,47,48,49,50,
              *range(55,84), *range(87,117)]) - {52,84}
KEY = re.compile(r'^[A-Z]{14}-[A-Z]{10}-[A-Z]$')


def digest(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()


def versions():
    numerical = reference_prepare.verify_numerical_backend()
    actual = {'python': platform.python_version(), 'polars': pl.__version__,
              'fastexcel': fastexcel.__version__, 'rdkit': rdBase.rdkitVersion,
              'inchi': inchi.GetInchiVersion(), 'numerical_backend': numerical}
    manifest = json.loads((ROOT / 'testdata/reference/rdkit.json').read_text())
    if (actual['python'] != manifest['runtime']['version'] or
        actual['rdkit'] != manifest['version'] or
        actual['polars'] != '2.2.0' or actual['fastexcel'] != '0.21.0'):
        raise RuntimeError(f'reference environment mismatch: {actual}')
    return actual


def blank(value):
    return value is None or not value.strip()


def classify(text):
    if blank(text):
        return 'missing_source', []
    mol = Chem.MolFromSmiles(text, sanitize=False)
    if mol is None:
        return 'syntax_error', []
    numbers = sorted({a.GetAtomicNum() for a in mol.GetAtoms()})
    if not numbers or 0 in numbers:
        return 'indeterminate', numbers
    if any(n in METALS for n in numbers):
        return 'metal', numbers
    if 6 not in numbers:
        return 'no_carbon', numbers
    return 'eligible', numbers


def reference(text):
    if blank(text):
        return {'status': 'missing_target'}
    # The observed workbooks have no independent-target separators. A dot
    # denotes a single disconnected SMILES graph, not an independent list.
    mol = Chem.MolFromSmiles(text)
    if mol is None:
        return {'status': 'target_parse_error'}
    try:
        fragments = Chem.GetMolFrags(mol, asMols=True, sanitizeFrags=True)
        keys = [inchi.MolToInchiKey(f) for f in fragments]
        canon = [Chem.MolToSmiles(f, isomericSmiles=True) for f in fragments]
        if any(not KEY.fullmatch(k) for k in keys):
            raise ValueError('invalid or empty component Standard InChIKey')
        classification, elements = classify(text)
        result = {'status': 'ok', 'component_keys': keys, 'canonical_fragments': canon,
                  'classification': classification, 'elements': elements}
    except Exception as exc:
        return {'status': 'reference_error', 'error': f'{type(exc).__name__}: {exc}'}
    try:
        whole = inchi.MolToInchiKey(mol)
        if not KEY.fullmatch(whole):
            raise ValueError('invalid or empty whole Standard InChIKey')
        result.update(whole_key=whole, whole_status='ok')
    except Exception as exc:
        result.update(whole_key=None, whole_status='reference_error',
                      whole_error=f'{type(exc).__name__}: {exc}')
    return result



def prepare(source, output):
    env = versions()
    source, output = Path(source).resolve(), Path(output).resolve()
    if output.exists():
        raise FileExistsError(f'output must be fresh: {output}')
    output.parent.mkdir(parents=True, exist_ok=True)
    stage = Path(tempfile.mkdtemp(prefix=output.name + '.incomplete-', dir=output.parent))
    counters, shards, selected = Counter(), [], 0
    try:
        with (stage / 'selection.jsonl').open('w', encoding='utf-8', newline='\n') as runner:
            for i in range(1, 14):
                workbook = source / f'DSSToxDump{i}.xlsx'
                input_hash = digest(workbook)
                sheets = pl.read_excel(workbook, engine='calamine', sheet_id=0,
                                       schema_overrides={k: pl.String for k in FIELDS},
                                       drop_empty_rows=False)
                if list(sheets) != ['Sheet 1']:
                    raise ValueError(f'{workbook}: unexpected sheets {list(sheets)}')
                frame = sheets['Sheet 1']
                if frame.columns != HEADERS:
                    raise ValueError(f'{workbook}: unexpected columns {frame.columns}')
                frame = frame.select(FIELDS)
                rows = []
                for row_number, row in enumerate(frame.iter_rows(named=True), 2):
                    classification, elements = classify(row['SMILES'])
                    ref = ({'status': 'not_evaluated_excluded'} if classification in ('metal', 'no_carbon')
                           and not blank(row['MS_READY_SMILES']) else reference(row['MS_READY_SMILES']))
                    identity = f'{workbook.name}:Sheet 1:{row_number}'
                    counters['total'] += 1
                    counters['input_' + classification] += 1
                    counters['input_' + classification + ('_target_missing' if blank(row['MS_READY_SMILES']) else '_target_present')] += 1
                    counters['target_' + ref['status']] += 1
                    if ref['status'] == 'ok':
                        counters['target_whole_' + ref['whole_status']] += 1
                    counters['missing_source_and_target'] += int(blank(row['SMILES']) and blank(row['MS_READY_SMILES']))
                    if ref['status'] == 'ok' and classification != ref['classification']:
                        counters['classification_disagreement'] += 1
                    record = {'id': identity, 'workbook': workbook.name, 'sheet': 'Sheet 1',
                              'physical_row': row_number, 'dtxsid': row['DTXSID'],
                              'smiles': row['SMILES'], 'target': row['MS_READY_SMILES'],
                              'original_inchikey': row['INCHIKEY'], 'classification': classification,
                              'elements': elements, 'reference_json': json.dumps(ref, sort_keys=True, separators=(',', ':'))}
                    rows.append(record)
                    if classification == 'eligible' and ref['status'] == 'ok':
                        selection = {'id': identity, 'smiles': row['SMILES'], 'target': row['MS_READY_SMILES'],
                                     'component_keys': ref['component_keys'], 'whole_key': ref['whole_key'],
                                     'canonical_fragments': ref['canonical_fragments']}
                        runner.write(json.dumps(selection, ensure_ascii=False, separators=(',', ':')) + '\n')
                        selected += 1
                shard = stage / f'workbook-{i:02}.parquet'
                pl.DataFrame(rows, schema={'id': pl.String, 'workbook': pl.String, 'sheet': pl.String,
                    'physical_row': pl.UInt32, 'dtxsid': pl.String, 'smiles': pl.String,
                    'target': pl.String, 'original_inchikey': pl.String, 'classification': pl.String,
                    'elements': pl.List(pl.UInt16), 'reference_json': pl.String}).write_parquet(shard, compression='zstd')
                if digest(workbook) != input_hash:
                    raise ValueError(f'{workbook}: source changed during extraction')
                shards.append({'input': str(workbook), 'input_sha256': input_hash, 'rows': len(rows),
                               'name': shard.name, 'sha256': digest(shard),
                               'schema': {k: str(v) for k, v in pl.read_parquet_schema(shard).items()}})
                print(f'{workbook.name}: {len(rows)} rows, selected {selected}', flush=True)
        manifest = {'schema': SCHEMA, 'versions': env, 'profile': {'criterion': 'input carbon present and no listed metal; operational, not taxonomy',
                    'metals': sorted(METALS), 'metalloids': 'B Si Ge As Sb Te Po treated as nonmetals',
                    'carbon_only': 'eligible including CO2 and carbonate when no metal',
                    'target_lists': 'none evidenced; dot denotes disconnected graph; CXSMILES retained'},
                    'source_provenance': 'release and redistribution rights unverified',
                    'tool_sha256': digest(Path(__file__)), 'shards': shards, 'counts': dict(counters),
                    'selection': {'name': 'selection.jsonl', 'rows': selected, 'sha256': digest(stage / 'selection.jsonl')}}
        (stage / 'manifest.json').write_text(json.dumps(manifest, indent=2, sort_keys=True) + '\n')
        os.rename(stage, output)
    except BaseException:
        # Preserve failed preparation for diagnosis; never publish it as complete.
        print(f'Incomplete preparation retained at {stage}', file=sys.stderr)
        raise


def verify(folder):
    folder = Path(folder).resolve()
    manifest = json.loads((folder / 'manifest.json').read_text())
    if manifest['schema'] != SCHEMA or manifest['tool_sha256'] != digest(Path(__file__)):
        raise ValueError('snapshot schema or tool checksum mismatch')
    if manifest['versions'] != versions():
        raise ValueError('snapshot environment mismatch')
    if [s['name'] for s in manifest['shards']] != [f'workbook-{i:02}.parquet' for i in range(1, 14)]:
        raise ValueError('snapshot shard inventory mismatch')
    total = 0
    for shard in manifest['shards']:
        path = folder / shard['name']
        if digest(path) != shard['sha256'] or digest(shard['input']) != shard['input_sha256']:
            raise ValueError(f'shard or input changed: {path}')
        if {k: str(v) for k, v in pl.read_parquet_schema(path).items()} != shard['schema']:
            raise ValueError(f'shard schema changed: {path}')
        count = pl.scan_parquet(path).select(pl.len()).collect().item()
        if count != shard['rows']:
            raise ValueError(f'shard count changed: {path}')
        total += count
    selection = manifest['selection']
    path = folder / selection['name']
    if digest(path) != selection['sha256']:
        raise ValueError('selection digest mismatch')
    with path.open(encoding='utf-8') as stream:
        count = sum(1 for _ in stream)
    if count != selection['rows'] or total != manifest['counts']['total']:
        raise ValueError('snapshot count mismatch')
    print(json.dumps({'verified_rows': total, 'selected': count}, sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("prepare"); p.add_argument("source"); p.add_argument("output")
    p = sub.add_parser("verify"); p.add_argument("folder")
    args = parser.parse_args()
    if args.command == "prepare": prepare(args.source, args.output)
    else: verify(args.folder)

if __name__ == "__main__": main()
