import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import polars as pl
import dsstox_msready as audit


class AuditTests(unittest.TestCase):
    def test_input_classification_and_reference_distinctions(self):
        self.assertEqual(audit.classify('CCO.[Cl-]')[0], 'eligible')
        self.assertEqual(audit.classify('CCO.[Na+]')[0], 'metal')
        self.assertEqual(audit.classify('[Cl-]')[0], 'no_carbon')
        self.assertEqual(audit.classify('O=C=O')[0], 'eligible')
        self.assertEqual(audit.classify('*C')[0], 'indeterminate')
        self.assertEqual(audit.classify('C(')[0], 'syntax_error')
        self.assertEqual(audit.classify('  ')[0], 'missing_source')
        self.assertEqual(audit.reference('  ')['status'], 'missing_target')
        self.assertEqual(audit.reference('C(')['status'], 'target_parse_error')
        self.assertNotEqual(audit.reference('C')['whole_key'], audit.reference('[13CH4]')['whole_key'])
        ref = audit.reference('CCO.CC(=O)O')
        self.assertEqual(len(ref['component_keys']), 2)
        self.assertNotIn(ref['whole_key'], ref['component_keys'])

    def test_whole_key_failure_does_not_discard_components(self):
        real = audit.inchi.MolToInchiKey
        def generate(mol):
            if len(audit.Chem.GetMolFrags(mol)) > 1:
                raise ValueError('whole failed')
            return real(mol)
        with patch.object(audit.inchi, 'MolToInchiKey', side_effect=generate):
            result = audit.reference('CCO.CC(=O)O')
        self.assertEqual(result['status'], 'ok')
        self.assertEqual(result['whole_status'], 'reference_error')
        self.assertIsNone(result['whole_key'])
        self.assertEqual(len(result['component_keys']), 2)

    def test_snapshot_preserves_rows_and_rejects_corruption(self):
        rows = [dict.fromkeys(audit.HEADERS) for _ in range(4)]
        rows[0].update(DTXSID='D1', SMILES='CCO', MS_READY_SMILES='OCC', INCHIKEY='original')
        rows[1].update(DTXSID='D1', SMILES='CCO.[Cl-]', MS_READY_SMILES='CCO')
        rows[2].update(DTXSID='D3', SMILES='[Na+]', MS_READY_SMILES=None)
        rows[3].update(DTXSID=None, SMILES='C(', MS_READY_SMILES=' ')
        frame = pl.DataFrame(rows, schema={field: pl.String for field in audit.HEADERS})
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp); source = root / 'source'; source.mkdir()
            for n in range(1, 14): (source / f'DSSToxDump{n}.xlsx').write_bytes(b'input')
            with patch.object(audit.pl, 'read_excel', return_value={'Sheet 1':frame}), patch.object(audit, 'versions', return_value={'reference':'test'}):
                audit.prepare(source, root / 'snapshot')
                audit.verify(root / 'snapshot')
                manifest = json.loads((root / 'snapshot/manifest.json').read_text())
                self.assertEqual(manifest['counts']['total'], 52)
                self.assertEqual(manifest['selection']['rows'], 26)
                shard = pl.read_parquet(root / 'snapshot/workbook-01.parquet')
                self.assertEqual(shard['physical_row'].to_list(), [2, 3, 4, 5])
                self.assertEqual(shard['target'].to_list(), ['OCC', 'CCO', None, ' '])
                self.assertEqual(shard['dtxsid'].to_list(), ['D1', 'D1', 'D3', None])
                (root / 'snapshot/selection.jsonl').write_text('corrupt')
                with self.assertRaises(ValueError): audit.verify(root / 'snapshot')
                (root / 'snapshot/workbook-01.parquet').unlink()
                with self.assertRaises(FileNotFoundError): audit.verify(root / 'snapshot')

    def test_summary_tracks_extra_and_missing_and_literal(self):
        row = {'id':'test:2', 'smiles':'CCO', 'target':'OCC', 'component_keys':['A'],
               'whole_key':'B', 'canonical_fragments':['CCO']}
        common = {'index':0, 'input':json.dumps(row), 'actual_status':0}
        key = dict(common, profile={'projection':'full_key_set'}, same=False,
                   actual=[['B'], [['B', 'CCO', 1]]])
        literal = dict(common, profile={'projection':'literal_smiles'}, same=False,
                       actual=['CCO', [['B', 'CCO', 1]]])
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp); report = root / 'report'; output = root / 'rows'
            report.write_text(json.dumps(key)+'\n'+json.dumps(literal)+'\n')
            (root / 'selection').write_text(json.dumps(row)+'\n')
            with patch.object(audit, 'versions', return_value={'reference':'test'}):
                audit.summarize(report, output, __file__, root / 'selection')
            categories = json.loads(output.read_text())['categories']
            self.assertIn('extra_products', categories)
            self.assertIn('missing_products', categories)
            self.assertIn('identifier_disagreement', categories)
            self.assertNotIn('spelling_only', categories)
            self.assertNotIn('literal_match', categories)
            key['same'] = True
            row['component_keys'] = ['LFQSCWFLJHTTHZ-UHFFFAOYSA-N']
            key['input'] = literal['input'] = json.dumps(row)
            key['actual'] = [['LFQSCWFLJHTTHZ-UHFFFAOYSA-N'], [['LFQSCWFLJHTTHZ-UHFFFAOYSA-N', 'CCO', 1]]]
            report.write_text(json.dumps(key)+'\n'+json.dumps(literal)+'\n')
            (root / 'selection').write_text(json.dumps(row)+'\n')
            with patch.object(audit, 'versions', return_value={'reference':'test'}):
                audit.summarize(report, root / 'rows2', __file__, root / 'selection')
            self.assertIn('spelling_only', json.loads((root / 'rows2').read_text())['categories'])
            # Same total multiplicity, different per-key counts must be reported.
            row['component_keys'] = ['A', 'A', 'B']
            key['input'] = literal['input'] = json.dumps(row)
            key['actual'] = [['A', 'B'], [['A', 'CCO', 1], ['B', 'CCO', 2]]]
            report.write_text(json.dumps(key)+'\n'+json.dumps(literal)+'\n')
            (root / 'selection').write_text(json.dumps(row)+'\n')
            with patch.object(audit, 'versions', return_value={'reference':'test'}):
                audit.summarize(report, root / 'rows3', __file__, root / 'selection')
                self.assertIn('multiplicity_difference', json.loads((root / 'rows3').read_text())['categories'])
                (root / 'selection').write_text(json.dumps(row)+'\n'+json.dumps(row)+'\n')
                with self.assertRaises(ValueError):
                    audit.summarize(report, root / 'truncated', __file__, root / 'selection')


if __name__ == '__main__': unittest.main()
