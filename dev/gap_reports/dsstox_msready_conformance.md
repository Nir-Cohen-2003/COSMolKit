# DSSTox MSReady conformance audit

Measured 2026-11-30; documented 2026-12-01. This is evidence for the finite
Native MSReady profile and the supplied workbook bytes, not a claim of
historical KNIME/Indigo or EPA production equivalence. The applicable
[development principles](../policy_invariants.md),
[source reproduction protocol](../source_reproduction_protocol.md), and
[MSReady pipeline plan](../plans/msready_pipeline_plan.md) govern the work.

## Scope and reproducibility

The audit read the first sheet of all 13 supplied DSSTox workbooks in numeric
order. They contained 1,218,248 data rows, including 731,783 non-null target
cells. The exact workbook release, authoritative download and redistribution
terms were not verified. Source files and bulk derivatives remain local; do
not redistribute them on an assumed license. The local preparation manifest
binds the workbook hashes and counts, versions, profile, shard schemas and
hashes, and the frozen selection hash. The audited manifest SHA-256 was
`8a7ea0cfaff629f010fbccd2ffd595a4f96c9f87dc9e4728d64b23be08a771a3`;
the selection SHA-256 was
`863e197f4fc7371a4c65092287a7f2d4aa0128b3ddd7aee6790cb394806eee55`.
These identify the local snapshot, not a published DSSTox release.

Preparation used CPython 3.13.12, Polars 2.2.0, fastexcel 0.21.0, RDKit
2026.09.2 and Standard InChI 1.07.3, with the numerical backend verified against
[the reference manifest](../../testdata/reference/rdkit.json). It preserves
workbook, sheet and physical row, DTXSID, original and target text, original
record key, duplicate rows, missing cells and classification/reference errors.
The original-record `INCHIKEY` was not assumed to identify the MS-ready
target: full reference keys were independently generated from target SMILES.
One target contained CXSMILES metadata, which remained part of that structure;
no independent target-list separator was observed. A dot denotes a disconnected
SMILES graph, not an inferred list of separate targets.

The audit-only selection classified the parsed **input** graph by atomic
numbers. It excluded records containing a listed metal or no carbon, while
retaining metal-free spectator salts. Wildcards, syntax failures, blank inputs
and blank or unusable targets were recorded separately. B, Si, Ge, As, Sb, Te
and Po were treated as nonmetals for this operational profile; carbon-only
CO2 and metal-free carbonates were eligible. This carbon criterion is not a
complete chemical taxonomy, and the filter does not change the Native
pipeline. The resulting frozen selection contained 726,865 rows. Some eligible
metalloids remain unsupported by Native; their failures are retained.

The registered parity task evaluated each input once through the public indexed
MSReady batch. It compared the sorted distinct **full** Standard InChIKeys of
all target fragments with those of all emitted products; a matching subset with
an extra product fails. The disconnected whole-graph key is recorded separately
and is never compared to an individual product key. Multiplicity differences
are reported separately. Literal agreement compares the raw target field with
Native product SMILES joined in Native output order, once per distinct product.
Independent RDKit canonicalization of both sides provides a separate
representation-normalized metric. The report retains row identities, complete
product identities and individual failures; comparison does not regenerate its
references. [Parity test instructions](../../parity-tests/README.md#local-dsstox-msready-audit)
cover the fixed recipe, preparation, verification and caller-supplied snapshot.

## Results

Both runs completed all 726,865 selected rows without timeouts or crashes. The
key result treats the 1,865 Native errors as nonmatches. Both corpus commands
and their harnesses exited 1 because mismatches and errors remain.

| Metric | Baseline | Corrected | Denominator |
|---|---:|---:|---|
| Full-key set matches | 539,918 (74.2804%) | 722,730 (99.4311%) | 726,865 selected rows |
| Literal SMILES matches | 76,070 (10.4924%) | 76,070 (10.4924%) | 725,000 successful rows |
| Independently canonicalized SMILES matches | 538,653 (74.2970%) | 720,728 (99.4108%) | 725,000 successful rows |

The row-paired full-key comparison found 182,812 gains, zero losses, 539,918
unchanged matches, 2,270 persistent key mismatches and 1,865 persistent Native
errors. Among successful rows, two produced no Native product and none produced
multiple products. Thus this corpus did not measure cases with an expected parent
plus an extra retained organic component. Separate fixed regressions cover
catalogue chloride/sulfate exclusion and retention of an eligible organic
co-component; they do not establish a corpus-wide rate for that behavior.

Of the 2,270 successful key mismatches, 1,407 differ only in the final
protonation indicator, 268 first differ in the second key block, 593 differ in
the first block, and two have no product. These describe key blocks, not a
complete causal classification. One protonation example records a Native
reservoir-protonation event; a stereo example retains target stereo that the
Native profile removes; one zero-product example matches an exact catalogue
exclusion. A review of the 593 first-block differences found charge or adopted
group-rule events in each; a mismatch alone does not authorize a new rule.
The 1,865 errors comprise 929 invalid-valence failures, 935 unsupported
retained-metal/metalloid cases and one unsupported CXSMILES polymer metadata
case. They remain visible rather than being reclassified as exclusions.

## Correction and validation

Previously, raw Kekulé graphs could reach aromaticity-dependent group-rule
guards before aromatic perception. For example, uppercase aniline could produce
an imine instead of the `PAYRUJLWNCNPSJ-UHFFFAOYSA-N` aniline key; the
corresponding aromatic graph did not. The detached owner now obtains aromatic
guard state from the core perception owner before group matching and refreshes
it on candidate graphs before canonical ranking and subsequent matching. A
validation-copy neutral-nitro repair is not installed as an analysis edit.
When owner perception demotes an existing aromatic-order bond, the owner’s
nonaromatic single/double order is projected with the flag; other bond orders
and unrelated state remain unchanged. This preserves coherent valence for an
observed As/O structure without an element-specific rule.

The rewrite application now invalidates computed properties on the precise
changed bond endpoints and H/charge participants. Expected-state validation
likewise accounts for computed-property invalidation on edited bonds, including
an explicit-H transfer bond, while retaining ordinary properties and full
protected-state comparisons. The original detached graph remains unchanged.
Fixed regressions retain genuine nonaromatic enamine/enol edits, aromatic and
Kekulé pairs, post-edit aromaticity, explicit and isotopic H, source-catalogue
salts, organic co-components and the owner-demoted bond case. An intermediate
corpus run exposed one introduced valence regression; the corrected rerun
restored that row and had zero paired losses.

On the corrected source, formatting and owner checks passed, as did 114 owner
release tests, six strict facade tests, 40 parity-library tests, ten targeted
Python tests and 12 public text/graph smoke checks. The audit-specific Python
suite passed four tests. Generic parity-tools Python discovery ran 21 tests:
20 passed and one existing tautomer-catalogue test errored because the pinned
upstream `tautomerTransforms.v1.in` file was absent.

The full unexcluded workspace strict gate is **blocked**, not passed. An
earlier attempt exited 101 because
`third_party/rdkit/Code/GraphMol/atomic_data.cpp` was missing. After the final
correction the same prerequisite was reconfirmed absent; the latest-source
attempt was interrupted while compiling an unrelated target and exited 130,
so it did not complete. No fixture expectation or workspace selection was
weakened to obtain these results.
