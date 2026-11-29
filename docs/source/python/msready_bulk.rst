Native MSReady and rectangular bulk similarity
==============================================

MSReady uses the Native profile and returns detached products with identifiers,
origins, atom and bond mappings, exclusions, events and diagnostics. It does not
modify the input molecule. A failure is a typed ``MsReadyFailure`` with partial
original and evidence when available. ``original_smiles`` is archival metadata;
``source_smiles`` records the text actually parsed.

.. code-block:: python

   import cosmolkit as ck

   result = ck.msready_from_smiles("CCO.CCO.CN", ck.MsReadyParams(record_id="sample"))
   for product in result.products:
       print(product.canonical_smiles, product.inchi_key, product.multiplicity)
   batch = ck.msready_from_smiles_list(["CCO", "invalid"], execution=ck.MsReadyBatchParams(n_jobs=2))
   for record in batch.records:
       print(record.index, record.result, record.error)

The internally parallel batch preserves input order, individual failures and
native results. A shared parameter object or an aligned parameter list may be
supplied. No RDKit parity or legacy ``frag_match`` behavior is implied.

For repeated screening, prepare the right axis once and reuse it. Prepared
fingerprint batches contain ordered optional fingerprints, valid masks, indexed
typed failures and serializable provenance. Batches constructed directly or
returned by other producers have no preparation metadata; bulk comparison
rejects them until prepared with an explicit configuration. Configurations and
actual widths must be
compatible; density-folded fingerprints can have different widths and are
rejected globally before output is written. Precomputed fingerprints carry a
*caller-declared*, not verified, configuration.

.. code-block:: python

   import numpy as np
   import cosmolkit as ck

   config = ck.FingerprintConfig.morgan(ck.MorganFingerprintParams())
   right = ck.FingerprintBatch.from_smiles(["CCO", "CCN", "C"], config=config)
   left = ck.FingerprintBatch.from_smiles(["CCO", "invalid"], config=config)
   out = np.empty((len(left), len(right)), dtype=np.float32)
   result = ck.cross_similarity(left, right, out=out)
   assert result.scores is out
   print(result.row_mask, result.column_mask, result.scores)

``cross_similarity_smiles`` combines preparation and scoring. Invalid inputs
produce NaN rows or columns; inspect the indexed errors rather than treating
NaNs as a chemical similarity. Scores are scalar native Tanimoto rounded to
float32. Empty axes are supported. Parameters control preparation chunks,
rectangular tile dimensions and the native worker count.

``out`` may be a writable native-endian aligned C-contiguous two-dimensional
float32 NumPy array or ``numpy.memmap`` of the exact shape; it is returned by
identity. Do not resize, mutate or access it concurrently through any alias
while the operation runs. The caller must provide exclusive access even when
NumPy releases the GIL or a file mapping is shared. A failure or interrupt
while committing tiles can leave completed tiles written; the original Python
exception carries ``completed_tiles`` when available. Global configuration,
width and output validation failures occur before any writes.

Native scoring holds at most one result tile in flight, in addition to the
input fingerprints and destination. This bounds scratch storage, not total
matrix storage, OS page cache or process RSS. A memmap avoids an in-memory
matrix allocation but does not bound page cache.

Native MSReady retains eligible components, deduplicates identical products
using multiplicity and origins, preserves isotope accounting and removes stereo
according to the Native profile. It applies no general carbon filter and does
not select a first or largest product for an application. See each result's
status, exclusions, event locations and atom dispositions rather than assuming
that every input produces a product.
Detached topology snapshots expose atom degrees in atom order through
``topology.degrees``, along with ``atoms``, ``bonds``, ``substance_groups`` and
``stereo_groups``. Atom and bond fields are read-only properties; bond
``is_conjugated`` retains the stored annotation. Invalid adjacency raises the
native topology validation error.

Morgan configuration forwards generator settings, optional root/ignored atoms,
custom invariants, conformer ID and feature-pattern query stored state. Ordinary
topological configuration forwards path, bond, hydrogen, density folding and
call options. Neither API asserts RDKit bit-for-bit fingerprint identity. The
batch metadata's ``to_dict()`` contains JSON-compatible effective configuration,
parser settings, origin and actual widths; feature-pattern descriptors are
one-way stored-state descriptions, not SMARTS serialization.

The execution defaults are ``batch_size=256``, ``tile_rows=256``,
``tile_cols=1024``, ``n_jobs=None`` and ``progress_bar=False``. All explicit
sizes and worker counts must be positive. A file-backed tile is complete after
the copy, not after a disk flush: call ``memmap.flush()`` as required by the
consumer before recording its own completed blocks. There is no built-in cache,
resume policy or crash-durability guarantee.

Both wheel, Conda package and runtime report version 0.6.4. Reproducible local
build and test commands are documented in ``python/dev.md``.

Detached molecule property values of kind ``StringVector`` expose
``as_string_vector()`` for strict UTF-8 text and ``as_string_vector_bytes()``
for exact ordered byte payloads. The text form raises on invalid UTF-8; use the
bytes form when preserving arbitrary source bytes.

Python API reference
====================

The following signatures use ``Sequence`` from ``typing`` and ``ndarray``
from NumPy. Defaults shown as ``None`` are resolved to the corresponding
Native defaults, not alternative chemistry.

.. code-block:: python

   msready_from_smiles(smiles: str, params: MsReadyParams | None = None) -> MsReadyResult
   msready_from_smiles_list(smiles: Sequence[str],
                            params: MsReadyParams | Sequence[MsReadyParams] | None = None,
                            *, execution: MsReadyBatchParams | None = None) -> MsReadyBatchResult
   cross_similarity(left: FingerprintBatch, right: FingerprintBatch, *,
                    params: BulkSimilarityParams | None = None,
                    out: ndarray | None = None) -> BulkSimilarityResult
   cross_similarity_smiles(left_smiles: Sequence[str], right_smiles: Sequence[str], *,
                           config: FingerprintConfig, parse_params: SmilesParseParams | None = None,
                           params: BulkSimilarityParams | None = None,
                           out: ndarray | None = None) -> BulkSimilarityResult

   FingerprintConfig.morgan(params: MorganFingerprintParams) -> FingerprintConfig
   FingerprintConfig.topological(params: TopologicalFingerprintParams) -> FingerprintConfig
   FingerprintBatch.from_smiles(smiles: Sequence[str], *, config: FingerprintConfig,
                                parse_params: SmilesParseParams | None = None,
                                execution: BulkSimilarityParams | None = None) -> FingerprintBatch
   FingerprintBatch.from_fingerprints(fingerprints: Sequence[Fingerprint | None], *,
                                      config: FingerprintConfig) -> FingerprintBatch
   MsReadyParams(*, record_id=None, original_smiles=None, max_edits=1024,
                 max_matches_per_sweep=4096)
   MsReadyBatchParams(*, n_jobs=None, progress_bar=False)
   BulkSimilarityParams(*, batch_size=256, tile_rows=256, tile_cols=1024,
                        n_jobs=None, progress_bar=False)

MSReady parameters and outcomes
-------------------------------

``record_id`` and ``original_smiles`` default to ``None`` and are caller
metadata; archival ``original_smiles`` does not replace the parsed source.
``max_edits`` limits transformations per input and ``max_matches_per_sweep``
limits candidates in a sweep. Both must be positive: zero is an ``InvalidInput``
failure; exceeding a limit produces ``TransformationLimit`` rather than a
partial success. Failures carry ``kind``, ``stage``, ``context``, optional
``original`` and ``evidence`` with location and accumulated diagnostics.

A successful result has ``status.tag`` equal to ``MsReadyStatusTag.Products``
or ``MsReadyStatusTag.NoEligibleComponent``. The latter is a successful record
with no products, not an error. ``products``, ``original``, ``input_link``,
``run_info``, ``exclusions``, ``events``, ``warnings`` and
``atom_dispositions`` remain available. In batch, ``records`` are in input
order; each has ``index`` and exactly one of ``result`` or ``error``.
``valid_mask`` marks successful records, including no-eligible records. Pass
one ``MsReadyParams`` to share it, or an exactly aligned sequence to associate
parameters with each input; ``None`` uses defaults.

Fingerprint configuration reference
-----------------------------------

``MorganFingerprintParams`` exposes generator fields directly and defaults to ``radius=3``, ``include_chirality=False``,
``use_bond_types=True``, ``include_ring_membership=True``,
``only_nonzero_invariants=False``, ``include_redundant_environments=False``,
``fp_size=2048``, ``count_simulation=False``, ``count_bounds=None`` (resolved
to ``[1, 2, 4, 8]``), and ``bits_per_feature=1``. The same configuration defaults ``from_atoms=None``,
``ignore_atoms=None``, ``custom_atom_invariants=None``,
``custom_bond_invariants=None``, ``conformer_id=-1`` and ``invariants=None``.
The last selects default connectivity invariants; explicit
``MorganInvariants.Connectivity``, ``.Features`` and
``.FeaturePatterns(patterns)`` are also available. Radius controls environment
expansion; the chirality, bond-type and ring-membership switches select
invariant details, while the two remaining flags control nonzero and redundant
environments. ``fp_size`` and ``bits_per_feature`` control the dense bit
projection. Count simulation uses the configured ordered count thresholds.
``from_atoms`` and ``ignore_atoms`` select roots and exclusions, the custom
arrays supply atom or bond invariants, and ``conformer_id`` is forwarded to
the Native call. Optional empty vectors are not equivalent to absent vectors.
For count simulation, dense output requires
nonempty bounds and fewer bounds than ``fp_size``; invalid global settings fail
before any output write.

``TopologicalFingerprintParams`` defaults to ``min_path=1``, ``max_path=7``,
``fp_size=2048``, ``num_bits_per_feature=2``, ``use_hs=True``,
``target_density=0.0``, ``min_size=128``, ``branched_paths=True``,
``use_bond_order=True``, ``atom_invariants=None``, ``from_atoms=None`` and ``ignore_atoms=None``.
The path limits select path lengths, ``use_hs`` includes hydrogen paths,
``branched_paths`` permits branched paths, and ``use_bond_order`` controls
bond-order information. ``atom_invariants``, ``from_atoms`` and ``ignore_atoms`` are explicit
per-call overrides; ``num_bits_per_feature`` controls bit placement. A positive
``target_density`` enables density folding subject to ``min_size``. The
density option may fold individual fingerprints to different actual
widths. Any heterogeneous valid widths across either axis are rejected, even
when the other axis is empty; no padding or refolding is applied. Parser
settings can be supplied through ``SmilesParseParams``. The generated API
reference for ``MorganGeneratorParams``, ``MorganFingerprintParams`` and
``TopologicalFingerprintParams`` describes the individual fields.

Scores, execution and memory
----------------------------

The left input is the row axis and the right input the column axis:
``scores[i, j]`` compares ``left[i]`` with ``right[j]``. Every valid cell is
the Native scalar Tanimoto result rounded to float32; two zero-popcount
fingerprints score 0.0, and a zero-popcount fingerprint compared with a
nonempty fingerprint also scores 0.0. Missing or failed inputs produce NaN in
their row or column, not zero. Zero-length axes yield the corresponding empty
rectangular shape.

``BulkSimilarityResult`` exposes ``scores``, ``shape``, ``row_mask``,
``column_mask``, ``left_errors``, ``right_errors``, ``left_metadata``,
``right_metadata``, ``execution``, ``effective_n_jobs``, ``effective_width``,
``completed_tiles``, ``dtype``, ``layout`` and ``invalid_value``. Batch
``valid_mask`` and error ``index``, ``stage``, ``input``, ``family`` and
``cause`` preserve input alignment and native causes. ``metadata.to_dict()``
returns JSON-compatible provenance including ``schema_version``,
``cosmolkit_version``, family, parameters, parser, origin and actual widths;
its feature-pattern descriptors preserve stored state rather than serializing
SMARTS.

``n_jobs=None`` uses the current Rayon pool; an explicit positive ``n_jobs``
selects that many workers, and ``effective_n_jobs`` records the actual scoring
pool size. For fixed inputs and settings, scores and record order are
deterministic across supported worker counts and tile sizes; progress display
and the order in which individual work completes are not deterministic.

For output shape ``N x M`` and requested tile dimensions ``R x C``, scoring
holds at most one tile in flight and at most two tile-sized f32 score buffers:
approximately ``8 * min(R, N) * min(C, M)`` bytes of score scratch, plus
scheduler/container overhead. Fingerprints and input storage are additional;
a newly allocated float32 destination alone uses ``4 * N * M`` bytes, and a
memmap can additionally consume operating-system page cache. This is not a
bound on total RSS or on external aliases.

Feature availability
--------------------

Rust's default/full feature sets do not implicitly enable ``cap-msready``;
Rust callers opt in explicitly. The delivered Python wheel and Conda builds
explicitly enable ``cap-msready`` along with their existing capabilities.
This API is Native: no RDKit bit-identity or full workflow-equivalence claim is
made, and it imposes no application-specific first/largest product or general
carbon filter. Isotopes are retained in Native accounting and Native MSReady
removes stereo according to its profile.
