"""Reuse reference fingerprints and persist consumer-managed row blocks."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
import cosmolkit as ck

config = ck.FingerprintConfig.morgan(ck.MorganFingerprintParams())
reference = ck.FingerprintBatch.from_smiles(["CCO", "CCN", "C"], config=config)
query = ck.FingerprintBatch.from_smiles(["CCO", "C>>O"], config=config)
out = np.empty((len(query), len(reference)), dtype=np.float32)
result = ck.cross_similarity(query, reference, params=ck.BulkSimilarityParams(tile_rows=1), out=out)
assert result.scores is out
print(result.scores, result.row_mask, [failure.index for failure in result.left_errors])

# Resume bookkeeping is consumer-owned: persist completed row blocks only after
# successful calls and flush. Do not access the mapping while a call is active.
with TemporaryDirectory() as directory:
    path = Path(directory) / "scores.f32"
    mapped = np.memmap(path, mode="w+", dtype=np.float32, shape=(2, len(reference)))
    completed = []
    block = None
    for row, text in enumerate(["CCO", "CCN"]):
        block = mapped[row:row + 1, :]
        inputs = ck.FingerprintBatch.from_smiles([text], config=config)
        ck.cross_similarity(inputs, reference, out=block)
        mapped.flush()
        completed.append(row)
    reference_metadata = reference.metadata
    assert reference_metadata is not None
    metadata = json.dumps({"completed_rows": completed, "reference": reference_metadata.to_dict()})
    del block, mapped
    reopened = np.memmap(path, mode="r", dtype=np.float32, shape=(2, len(reference)))
    print(json.loads(metadata), reopened)

# Ordinary topological fingerprints are a separate explicit native config.
topological = ck.FingerprintConfig.topological(ck.TopologicalFingerprintParams())
print(ck.cross_similarity_smiles(["CCO"], ["CCN"], config=topological).scores)
