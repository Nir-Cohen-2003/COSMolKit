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
