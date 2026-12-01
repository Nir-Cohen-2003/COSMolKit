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


def report_rows(path):
    """Read two profile results per source, retaining identity and full products."""
    with Path(path).open(encoding='utf-8') as stream:
        while True:
            key_line = stream.readline()
            if not key_line:
                break
            literal_line = stream.readline()
            if not literal_line:
                raise ValueError('truncated two-profile report')
            key, literal = json.loads(key_line), json.loads(literal_line)
            row = json.loads(key['input'])
            if key['index'] != literal['index'] or key['input'] != literal['input'] or \
               key['profile']['projection'] != 'full_key_set' or \
               literal['profile']['projection'] != 'literal_smiles':
                raise ValueError('report profile/order corruption')
            yield row, key, literal


def summarize(report, output, executable, selection, baseline=None):
    versions()
    counts = Counter()
    representatives = {}
    prior = report_rows(baseline) if baseline else None
    with Path(selection).open(encoding='utf-8') as selection_stream:
        selection_rows = (json.loads(line) for line in selection_stream)
        with Path(output).open('x', encoding='utf-8') as dest:
            for row, key, literal in report_rows(report):
                try:
                    selected_row = next(selection_rows)
                except StopIteration as exc:
                    raise ValueError('report exceeds frozen selection') from exc
                if row != selected_row or key['index'] != counts['rows']:
                    raise ValueError('report differs from frozen selection or index')
                counts['rows'] += 1
                if key['actual_status'] != 0:
                    categories = ['native_error']
                    actual_products = []
                else:
                    actual_products = key['actual'][1]
                    actual_keys = {p[0] for p in actual_products}
                    expected_keys = set(row['component_keys'])
                    categories = ['key_match' if key['same'] else 'key_mismatch']
                    if not actual_products: categories.append('zero_products')
                    if len(actual_products) > 1: categories.append('multiple_products')
                    if actual_keys - expected_keys: categories.append('extra_products')
                    if expected_keys - actual_keys: categories.append('missing_products')
                    if expected_keys < actual_keys: categories.append('expected_subset_extra_products')
                    if Counter(row['component_keys']) != Counter({k: sum(p[2] for p in actual_products if p[0] == k) for k in actual_keys}):
                        categories.append('multiplicity_difference')
                    categories.append('literal_match' if literal['same'] else 'literal_mismatch')
                    try:
                        actual_canon = sorted(Chem.MolToSmiles(Chem.MolFromSmiles(p[1]), isomericSmiles=True)
                                              for p in actual_products for _ in range(p[2]))
                        if actual_canon == sorted(row['canonical_fragments']):
                            categories.append('canonical_match')
                            if not literal['same'] and key['same']: categories.append('spelling_only')
                            if not key['same']: categories.append('identifier_disagreement')
                        else:
                            categories.append('canonical_mismatch')
                    except Exception:
                        categories.append('actual_canonicalization_error')
                if prior is not None:
                    try:
                        old_row, old_key, _ = next(prior)
                    except StopIteration as exc:
                        raise ValueError('baseline report truncated') from exc
                    if old_row['id'] != row['id'] or old_row != row:
                        raise ValueError('baseline and final inputs differ')
                    old_ok = old_key['actual_status'] == 0 and old_key['same']
                    new_ok = key['actual_status'] == 0 and key['same']
                    categories.append('paired_win' if new_ok and not old_ok else
                                      'paired_loss' if old_ok and not new_ok else
                                      'paired_match' if new_ok else 'paired_mismatch')
                for category in categories:
                    counts[category] += 1
                    representatives.setdefault(category, {'id': row['id'], 'smiles': row['smiles'],
                        'target': row['target'], 'expected_keys': row['component_keys'],
                        'actual': key['actual'], 'actual_status': key['actual_status']})
                dest.write(json.dumps({'id':row['id'], 'categories':categories, 'actual':key['actual'],
                    'actual_status':key['actual_status'], 'expected_keys':row['component_keys'],
                    'target':row['target']}, ensure_ascii=False, separators=(',', ':')) + '\n')
        if next(selection_rows, None) is not None:
            raise ValueError('report truncated relative to frozen selection')
        if prior is not None and next(prior, None) is not None:
            raise ValueError('final report truncated')
    summary = {'counts':dict(counts), 'representatives':representatives, 'report_sha256':digest(report),
               'baseline_sha256':digest(baseline) if baseline else None, 'selection_sha256':digest(selection),
               'snapshot_manifest_sha256': digest(Path(selection).parent / 'manifest.json') if (Path(selection).parent / 'manifest.json').is_file() else None,
               'rows_sha256':digest(output),
               'executable':str(Path(executable).resolve()), 'executable_sha256':digest(executable),
               'sources':{str(p.relative_to(ROOT)):digest(p) for p in [Path(__file__),
                   ROOT / 'parity-tests/src/dsstox_msready.rs', ROOT / 'parity-tests/src/runner.rs',
                   ROOT / 'parity-tests/src/tasks.rs', ROOT / 'parity-tests/tools/prepare.py',
                   ROOT / 'parity-tests/Cargo.toml', ROOT / 'crates/cosmolkit-msready/src/pipeline.rs',
                   ROOT / 'crates/cosmolkit-msready/src/rules.rs', ROOT / 'crates/cosmolkit-msready/src/rewrite.rs',
                   ROOT / 'crates/cosmolkit-msready/src/finalize.rs']}, 'versions':versions()}
    summary_path = Path(str(output) + '.summary.json')
    with summary_path.open('x', encoding='utf-8') as dest:
        json.dump(summary, dest, indent=2, sort_keys=True); dest.write('\n')
    print(json.dumps(summary['counts'], sort_keys=True))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    p = sub.add_parser('prepare'); p.add_argument('source'); p.add_argument('output')
    p = sub.add_parser('verify'); p.add_argument('folder')
    p = sub.add_parser('summarize'); p.add_argument('report'); p.add_argument('output'); p.add_argument('--executable', required=True); p.add_argument('--selection', required=True); p.add_argument('--baseline')
    args = parser.parse_args()
    if args.command == 'prepare': prepare(args.source, args.output)
    elif args.command == 'verify': verify(args.folder)
    else: summarize(args.report, args.output, args.executable, args.selection, args.baseline)


if __name__ == '__main__': main()
