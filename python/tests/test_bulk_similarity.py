"""Installed Native bulk preparation, provenance and bounded NumPy output."""
import gc
import json

import numpy as np
import pytest
import cosmolkit as ck


def morgan_config(**kwargs):
    return ck.FingerprintConfig.morgan(ck.MorganFingerprintParams(**kwargs))


def prepared_metadata(batch: ck.FingerprintBatch) -> ck.FingerprintBatchMetadata:
    metadata = batch.metadata
    assert metadata is not None
    return metadata


def json_object(value: object) -> dict[str, object]:
    assert isinstance(value, dict)
    assert all(isinstance(key, str) for key in value)
    return {key: item for key, item in value.items() if isinstance(key, str)}


def json_list(value: object) -> list[object]:
    assert isinstance(value, list)
    return [item for item in value]


def test_feature_patterns_survive_python_handoffs_and_reuse():
    patterns = [ck.QueryGraph.from_smarts("[$([C]=O)]"), ck.QueryGraph.from_smarts("[N]")]
    invariants = ck.MorganInvariants.FeaturePatterns(patterns)
    params = ck.MorganFingerprintParams(invariants=invariants)
    reconstructed = ck.MorganFingerprintParams(invariants=params.invariants)
    config = ck.FingerprintConfig.morgan(params)
    copied_config = ck.FingerprintConfig.morgan(reconstructed)
    a = ck.FingerprintBatch.from_smiles(["CC=O", "CCN"], config=config)
    b = ck.FingerprintBatch.from_smiles(["CC=O", "CCN"], config=copied_config)
    a_metadata = prepared_metadata(a)
    b_metadata = prepared_metadata(b)
    assert a_metadata.configuration == b_metadata.configuration
    invariants_json = json_object(a_metadata.configuration["invariants"])
    assert invariants_json["kind"] == "feature_patterns"
    patterns_json = json_list(invariants_json["patterns"])
    assert len(patterns_json) == 2
    first, second = map(json_object, patterns_json)
    assert first != second
    first_graph = json_object(first["graph"])
    first_atom = json_object(json_list(first_graph["atoms"])[0])
    recursive = json_object(json_object(first_atom["predicate"])["predicate"])
    assert recursive["kind"] == "RecursiveSmarts"
    nested = json_object(json_object(recursive["value"])["graph"])
    nested_atoms = json_list(nested["atoms"])
    nested_first = json_object(nested_atoms[0])
    nested_second = json_object(nested_atoms[1])
    assert nested_first["properties"] == [{"key": {"bytes": list(b"_SmilesStart")}, "value": {"kind": "Int", "value": 1}}]
    assert json_object(nested_first["identity"])["atomic_number"] == 6
    assert json_object(nested_second["identity"])["atomic_number"] == 8
    del patterns, invariants, params, reconstructed, config, copied_config
    gc.collect()
    result = ck.cross_similarity(a, b)
    np.testing.assert_array_equal(np.diag(result.scores), np.ones(2, dtype=np.float32))
    assert a_metadata.to_dict() == json.loads(json.dumps(a_metadata.to_dict()))


@pytest.mark.parametrize("family", ["morgan", "topological"])
@pytest.mark.parametrize("jobs", [1, 2, 4])
def test_rectangular_scalar_parity_errors_and_reusable_reference(family, jobs):
    config = (morgan_config() if family == "morgan" else
              ck.FingerprintConfig.topological(ck.TopologicalFingerprintParams()))
    execution = ck.BulkSimilarityParams(batch_size=2, tile_rows=1, tile_cols=2, n_jobs=jobs)
    left = ck.FingerprintBatch.from_smiles(["CCO", "C>>O", "CCN"], config=config, execution=execution)
    right = ck.FingerprintBatch.from_smiles(["CCO", "C", "bad-smiles", "CCCl"], config=config, execution=execution)
    result = ck.cross_similarity(left, right, params=execution)
    assert result.shape == (3, 4) and result.scores.dtype == np.float32
    assert result.scores.flags.c_contiguous and result.row_mask == [True, False, True]
    assert result.column_mask == [True, True, False, True]
    assert result.effective_n_jobs == jobs and result.completed_tiles == 6
    assert result.left_errors[0].index == 1
    assert result.left_errors[0].stage == ck.FingerprintInputStage.Parse
    assert isinstance(result.left_errors[0].cause, ck.SmilesError)
    assert result.left_errors[0].input == "C>>O"
    assert np.isnan(result.scores[1, :]).all() and np.isnan(result.scores[:, 2]).all()
    for i, a in enumerate(left.fingerprints):
        for j, b in enumerate(right.fingerprints):
            if a is not None and b is not None:
                assert result.scores[i, j] == np.float32(a.tanimoto(b))
    convenience = ck.cross_similarity_smiles(["CCO", "C>>O", "CCN"], ["CCO", "C", "bad-smiles", "CCCl"], config=config, params=execution)
    np.testing.assert_array_equal(result.scores, convenience.scores)
    assert result.left_metadata.to_dict() == convenience.left_metadata.to_dict()
    np.testing.assert_array_equal(ck.cross_similarity(left, right, params=execution).scores, result.scores)


def test_precomputed_missing_provenance_and_prewrite_failures():
    config = morgan_config()
    left = ck.FingerprintBatch.from_fingerprints([ck.Fingerprint.from_on_bits(8, [0, 2]), None], config=config)
    right = ck.FingerprintBatch.from_fingerprints([ck.Fingerprint.from_on_bits(8, [0, 3])], config=config)
    assert prepared_metadata(left).origin == ck.FingerprintBatchOrigin.CallerDeclared
    assert prepared_metadata(left).actual_widths == [8, None]
    assert left.errors[0].stage == ck.FingerprintInputStage.MissingFingerprint
    assert left.errors[0].cause is None and left.errors[0].input is None
    assert ck.cross_similarity(left, right).scores[0, 0] == np.float32(1 / 3)
    wrong = ck.FingerprintBatch.from_fingerprints([ck.Fingerprint.from_on_bits(16, [0])], config=config)
    out = np.full((2, 1), 42, dtype=np.float32)
    with pytest.raises(ck.BulkSimilarityError) as caught:
        ck.cross_similarity(left, wrong, out=out)
    assert caught.value.kind == "incompatible_widths" and caught.value.side == "right"
    assert caught.value.index == 0 and caught.value.expected == 8 and caught.value.actual == 16
    assert (out == 42).all()
    other = ck.FingerprintBatch.from_fingerprints([ck.Fingerprint.from_on_bits(8, [])], config=ck.FingerprintConfig.topological(ck.TopologicalFingerprintParams()))
    with pytest.raises(ck.BulkSimilarityError, match="configurations"):
        ck.cross_similarity(left, other, out=out)
    assert (out == 42).all()
    with pytest.raises(ck.BulkSimilarityError) as caught:
        ck.cross_similarity(left, right, params=ck.BulkSimilarityParams(tile_rows=0), out=out)
    assert caught.value.kind == "invalid_parameter" and caught.value.parameter == "tile_rows"
    assert (out == 42).all()


def test_out_validation_ndarray_memmap_and_zero_axes(tmp_path):
    config = morgan_config()
    left = ck.FingerprintBatch.from_smiles(["CCO", "C"], config=config)
    right = ck.FingerprintBatch.from_smiles(["CCO", "CCN", "C"], config=config)
    expected = ck.cross_similarity(left, right).scores
    for out in (np.zeros((2, 3), np.float32), np.memmap(tmp_path / "matrix", mode="w+", dtype=np.float32, shape=(2, 3))):
        result = ck.cross_similarity(left, right, params=ck.BulkSimilarityParams(tile_rows=1, tile_cols=2), out=out)
        assert result.scores is out
        np.testing.assert_array_equal(out, expected)
    bad = [np.zeros((2, 3), np.float64), np.zeros((3, 2), np.float32), np.zeros((2, 6), np.float32)[:, ::2], np.zeros((2, 3), np.float32)[:, ::-1], np.zeros((2, 3), dtype=">f4"), np.ndarray((2, 3), dtype=np.float32, buffer=bytearray(25), offset=1)]
    readonly = np.zeros((2, 3), np.float32)
    readonly.flags.writeable = False
    bad.append(readonly)
    for out in bad:
        before = out.copy()
        with pytest.raises((TypeError, ValueError)):
            ck.cross_similarity(left, right, out=out)
        np.testing.assert_array_equal(out, before)
    empty = ck.FingerprintBatch.from_smiles([], config=config)
    for a, b, shape in ((empty, right, (0, 3)), (left, empty, (2, 0)), (empty, empty, (0, 0))):
        result = ck.cross_similarity(a, b)
        assert result.shape == shape and result.scores.shape == shape and result.completed_tiles == 0


def test_global_topological_config_error_retains_typed_cause():
    config = ck.FingerprintConfig.topological(ck.TopologicalFingerprintParams(min_path=0))
    with pytest.raises(ck.BulkSimilarityError) as caught:
        ck.FingerprintBatch.from_smiles([], config=config)
    assert caught.value.kind == "topological_config"
    assert isinstance(caught.value.__cause__, ck.TopologicalFingerprintError)


def test_empty_fingerprints_all_invalid_views_and_one_cell_tiles():
    config = morgan_config()
    empty_fp = ck.Fingerprint.from_on_bits(17, [])
    left = ck.FingerprintBatch.from_fingerprints([empty_fp, None], config=config)
    right = ck.FingerprintBatch.from_fingerprints([empty_fp], config=config)
    storage = np.full((4, 1), 77, dtype=np.float32)
    view = storage[1:3, :]
    result = ck.cross_similarity(left, right, params=ck.BulkSimilarityParams(tile_rows=1, tile_cols=1), out=view)
    assert result.scores is view and result.completed_tiles == 2
    assert result.scores[0, 0] == np.float32(empty_fp.tanimoto(empty_fp)) == 0
    assert np.isnan(result.scores[1, 0]) and storage[0, 0] == storage[3, 0] == 77
    invalid = ck.FingerprintBatch.from_fingerprints([None, None], config=config)
    all_invalid = ck.cross_similarity(invalid, invalid)
    assert np.isnan(all_invalid.scores).all() and all_invalid.effective_width is None
    for invalid in (ck.BulkSimilarityParams(batch_size=0), ck.BulkSimilarityParams(tile_rows=0),
                    ck.BulkSimilarityParams(tile_cols=0), ck.BulkSimilarityParams(n_jobs=0)):
        out = np.full((2, 1), 19, dtype=np.float32)
        with pytest.raises(ck.BulkSimilarityError):
            ck.cross_similarity(left, right, params=invalid, out=out)
        assert (out == 19).all()
    fortran = np.full((2, 2), 99, order="F", dtype=np.float32)
    with pytest.raises(ValueError):
        ck.cross_similarity(left, left, out=fortran)
    assert (fortran == 99).all()


def test_memmap_resumable_blocks_persist_and_moderate_shape(tmp_path):
    config = morgan_config()
    one = ck.Fingerprint.from_on_bits(64, [1, 5, 63])
    other = ck.Fingerprint.from_on_bits(64, [1, 9])
    right = ck.FingerprintBatch.from_fingerprints([one, other] * 48, config=config)
    path = tmp_path / "scores.f32"
    output = np.memmap(path, mode="w+", dtype=np.float32, shape=(128, 96))
    completed = []
    for start in range(0, 128, 32):
        left = ck.FingerprintBatch.from_fingerprints([one, other] * 16, config=config)
        block = output[start:start + 32, :]
        result = ck.cross_similarity(left, right, out=block, params=ck.BulkSimilarityParams(tile_rows=7, tile_cols=13, n_jobs=2))
        assert result.scores is block
        completed.append(start)
    output.flush()
    del output
    reopened = np.memmap(path, mode="r", dtype=np.float32, shape=(128, 96))
    assert completed == [0, 32, 64, 96]
    assert reopened[0, 0] == 1 and reopened[0, 1] == np.float32(one.tanimoto(other))
    assert reopened[127, 95] == 1


def test_density_folded_actual_widths_reject_before_output_even_empty_axis():
    config = ck.FingerprintConfig.topological(ck.TopologicalFingerprintParams(fp_size=1024, target_density=0.2, min_size=128))
    mixed = ck.FingerprintBatch.from_smiles(["CCO", "c1ccccc1C(=O)NCCN"], config=config)
    assert prepared_metadata(mixed).actual_widths == [128, 512]
    one = ck.FingerprintBatch.from_smiles(["CCO"], config=config)
    out = np.full((1, 2), 31, dtype=np.float32)
    with pytest.raises(ck.BulkSimilarityError) as caught:
        ck.cross_similarity(one, mixed, out=out)
    assert (caught.value.side, caught.value.index, caught.value.expected, caught.value.actual) == ("right", 1, 128, 512)
    assert (out == 31).all()
    empty = ck.FingerprintBatch.from_smiles([], config=config)
    with pytest.raises(ck.BulkSimilarityError, match="width"):
        ck.cross_similarity(empty, mixed)


def test_dense_count_simulation_config_rejected_before_any_output_write():
    config = morgan_config(fp_size=4, count_simulation=True)
    for smiles in ([], ["CCO"]):
        with pytest.raises(ck.BulkSimilarityError) as caught:
            ck.FingerprintBatch.from_smiles(smiles, config=config)
        assert caught.value.kind == "morgan_config"
        assert "Count bounds size is >= fingerprint size" in str(caught.value)
    with pytest.raises(ck.BulkSimilarityError):
        ck.FingerprintBatch.from_fingerprints([], config=config)
    out = np.full((1, 1), 37, dtype=np.float32)
    with pytest.raises(ck.BulkSimilarityError):
        ck.cross_similarity_smiles(["CCO"], ["CCN"], config=config, out=out)
    assert out[0, 0] == 37


def test_prepared_selection_remaps_failures_and_unprepared_batches_reject_output():
    config = morgan_config()
    batch = ck.FingerprintBatch.from_smiles(["CCO", "C>>O", "CN"], config=config)
    selected = batch[[1, 1, 0]]
    assert selected.valid_mask == [False, False, True]
    assert [error.index for error in selected.errors] == [0, 1]
    assert [error.input for error in selected.errors] == ["C>>O", "C>>O"]
    assert prepared_metadata(selected).actual_widths == [None, None, prepared_metadata(batch).actual_widths[0]]
    empty = batch[[]]
    assert len(empty) == 0 and empty.errors == [] and prepared_metadata(empty).actual_widths == []
    plain = ck.FingerprintBatch([ck.Fingerprint.from_on_bits(8, [1])])
    assert plain.metadata is None
    out = np.full((1, 1), 29, dtype=np.float32)
    with pytest.raises(ck.BulkSimilarityError) as caught:
        ck.cross_similarity(plain, plain, out=out)
    assert caught.value.kind == "missing_configuration"
    assert caught.value.side == "left" and out[0, 0] == 29
