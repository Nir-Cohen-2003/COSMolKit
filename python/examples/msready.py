"""Run Native MSReady scalar and ordered multi-product/failure records."""
import cosmolkit as ck

single = ck.msready_from_smiles("CCO.CCO.CN", ck.MsReadyParams(record_id="single"))
print([(p.canonical_smiles, p.inchi_key, p.multiplicity) for p in single.products])
batch = ck.msready_from_smiles_list(
    ["CCO.CCO.CN", "C>>O", "[Na+].[Cl-]"],
    ck.MsReadyParams(record_id="example"),
    execution=ck.MsReadyBatchParams(n_jobs=2),
)
for record in batch.records:
    error = record.error
    result = record.result
    if error is not None:
        print(record.index, error.kind, error.evidence.location.owner_category)
    elif result is not None:
        print(record.index, result.status.tag, [(p.canonical_smiles, p.inchi_key, p.multiplicity) for p in result.products])
