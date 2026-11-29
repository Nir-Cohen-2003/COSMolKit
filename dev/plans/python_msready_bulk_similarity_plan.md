# Implementation Plan

## Goal
Deliver the actual Native MSReady pipeline and native bounded-memory rectangular Tanimoto to Python, with complete typed outcomes, explicit fingerprint configuration, ndarray/memmap output, built-extension validation, and wheel/Conda/runtime versions aligned to 0.6.1.

## Authority, evidence, and execution gate

The authoritative evidence is `python-msready-bulk-context.md` from run `56311025-1227-4b0f-9113-888878fe5a97`, read completely. The user authorized implementation and the 0.6.1 alignment and removed the two earlier documentation blockers. Architecture, source reproduction, reading/validation requirements, and unrelated scope restrictions still apply. No Git operations, remote artifact uploads, new crate, ownership change or `frag_match` access is authorized. The user explicitly authorizes network dependency downloads and Pixi-only tooling; no `.venv` or `uv sync` workflow is permitted. The design oracle APPROVED the original plan. Previously observed offline failures: locked Cargo check exited 101 due to missing serde 1.0.229; offline Pixi publish exited 1 due to uncached build environment packages. These are historical evidence, not current permission blockers. Actual successful focused Pixi validation remains the implementation gate.

After oracle approval, persist this plan at `dev/plans/python_msready_bulk_similarity_plan.md`; do not rewrite the old crate-completion or MSReady history. One writer executes the ledger below in order. Every real task has a fresh preceding read of policy/source protocol plus its named focused readings. After a task changes tests, its immediately following real task runs those tests. Complete behaviors only; keep commands, exits, counts, failures, environment, and artifact paths in the plan/report. Fix ordinary in-scope failures and repeat affected checks; stop on missing authority, genuinely unavailable inputs, or an ownership/scope decision, not on an arbitrary time interval.

### Targeted confirmations beyond the handoff

These were needed because the handoff did not settle the concrete projection/API/version design:

- `dev/agent_plan_standard.md` and `dev/public_api_design.md:1–135`: receiver/category rules and the actual execution template.
- `python/src/canonical_detached_blocks.rs:1–59` and `canonical_property_values.rs` search: reusable readonly `TopologyBlock`/`MoleculeProperties` wrappers already exist. Do not invent a second graph model.
- `crates/cosmolkit-model/src/mapping.rs:38–100`: mappings contain atom and bond old-to-new/new-to-old arrays, with explicit missing rows. No Python `TopologyMapping` projection was found in the targeted search.
- `python/src/canonical_fingerprint_values.rs:1–205`, `canonical_topological.rs:45–129`: reuse complete existing Morgan call parameters and ordinary topological parameters, not a reduced ad-hoc settings dictionary.
- `crates/cosmolkit-batch/src/scheduler.rs`: `run_indexed` currently creates a selected pool per call; a reusable scheduler context avoids rebuilding a pool for every score tile.
- `python/src/drawing_binding.rs:4153`, `crates/cosmolkit/src/lib.rs:351`: Python `__version__` currently comes from `ck::version()`, i.e. the Rust workspace package version. Merely bumping `python/pyproject.toml` would leave the mismatch.
- `python/Cargo.toml`, `crates/cosmolkit/Cargo.toml`, and targeted manifest search: many local path requirements explicitly name `0.5.0-rc.15`. A coherent workspace-version change must update requirements to the changed local packages, without updating third-party dependencies.
- `crates/cosmolkit-msready/src/identify.rs:187–230`: the native identifier path is `mol_to_inchi` plus `inchi_to_inchi_key` with fresh local adapter state. Its transitive thread-safety still needs a focused implementation-time review and concurrent regression tests; no blanket thread-safety proof was inferred from this read.

## Proposed public contract (for oracle approval)

Names below are canonical snake_case, not compatibility aliases. Register the concrete canonical types/callables before Python exposure. Python's optional `None` parameters resolve to the same documented Rust value defaults, never alternate chemistry.

### 1. MSReady

Canonical additions in `cosmolkit`, gated by `cap-msready` (batch additionally requires `cap-batch`):

```rust
pub fn msready_from_smiles(
    smiles: &str,
    params: &MsReadyParams,
) -> Result<MsReadyResult, MsReadyFailure>;

pub enum MsReadyBatchInputParams {
    Shared(MsReadyParams),
    PerInput(Vec<MsReadyParams>),
}

pub fn msready_from_smiles_list(
    smiles: &[String],
    params: &MsReadyBatchInputParams,
    execution: &MsReadyBatchParams,
) -> Result<MsReadyBatchResult, BatchValidationError>;
```

`MsReadyBatchParams` has `n_jobs: Option<usize>` and `progress_bar: bool`, defaults `None` and `false`. No chemistry-error `raise` mode is added: every row completes and remains present. A wrong parameter-list length or invalid execution request is a request-level error before any row runs. Empty input is valid; `n_jobs=0` is still invalid. `None` jobs means the existing default Rayon pool; positive values choose one bounded pool. Progress reporting is native; Python progress callbacks are not exposed in this delivery.

Python signatures:

```python
msready_from_smiles(smiles: str, params: MsReadyParams | None = None) -> MsReadyResult
msready_from_smiles_list(
    smiles: Sequence[str],
    params: MsReadyParams | Sequence[MsReadyParams] | None = None,
    *, execution: MsReadyBatchParams | None = None,
) -> MsReadyBatchResult

Molecule.with_msready() -> MsReadyResult
Molecule.with_msready_with_params(params: MsReadyParams) -> MsReadyResult
```

The two molecule methods project the existing canonical methods. The text function calls **owner `standardize_smiles` directly through `cosmolkit`**, preserving its unsanitized parser configuration, explicit-H behavior, radical initialization, and actual source text. Do not implement the text function as `Molecule.from_smiles(...).with_msready()`.

Scalar failure raises the dedicated `MsReadyFailure` exception with complete typed attributes. Batch returns `MsReadyBatchResult.records` in exact input order; each frozen `MsReadyBatchRecord` has `index`, `result: MsReadyResult | None`, and `error: MsReadyFailure | None`, exactly one populated. Its `valid_mask` is true for both Products and NoEligibleComponent. Records contain native failures, not string-only `BatchError`s. A shared `MsReadyParams` is used unchanged for every row, including archival metadata; a per-input sequence must match cardinality exactly. Batch index does not replace native component/atom indices.

Project **all** fields in `crates/cosmolkit-msready/src/types.rs`:

- `MsReadyParams`, result, original, run info, input link, status, products, identifier diagnostics, composition entries, origins, exclusions, events, warnings, locations, failure evidence, stages and failure kinds.
- Proton-carrier, atom-disposition and hydrogen-disposition variants with every payload. Represent sum types as frozen typed tagged values with variant/payload getters, not `repr` strings. Expose a typed status tag plus all products; a convenience `result.products` returns the complete list, empty only for the explicit NoEligibleComponent status.
- Reuse existing detached `TopologyBlock`, `MoleculeProperties`, atom/bond/group values. Add readonly `AtomMapping`, `BondMapping`, `TopologyMapping` wrappers exposing both directions as `list[int | None]`; preserve indices and missing/appended rows. No live-product construction or mutable storage.
- Identifier message/log stay `bytes`, without lossy decoding. Keep all provenance, multiplicities, exclusion-template evidence, origins, isotope accounting and original topology/properties, including failure evidence after partial execution.
- Preserve native `max_edits=1024` and `max_matches_per_sweep=4096` and the distinction between global edit budget and per-sweep match budget; do not reinterpret zero/limits before consulting owner semantics.

The wrapper may share/retain native detached values to avoid deep-copying an entire result for each getter. Returned Python collections are detached copies/read-only values; edits to them must not affect stored results. Equality/normalized fixture helpers must inspect full typed payloads, not only SMILES.

### 2. Explicit fingerprint preparation

Add canonical `FingerprintConfig` with `Morgan(MorganFingerprintParams)` and `Topological(TopologicalFingerprintParams)` variants. Python exposes frozen constructors:

```python
FingerprintConfig.morgan(params: MorganFingerprintParams) -> FingerprintConfig
FingerprintConfig.topological(params: TopologicalFingerprintParams) -> FingerprintConfig

FingerprintBatch.from_smiles(
    smiles: Sequence[str], *, config: FingerprintConfig,
    parse_params: SmilesParseParams | None = None,
    execution: BulkSimilarityParams | None = None,
) -> FingerprintBatch
FingerprintBatch.from_fingerprints(
    fingerprints: Sequence[Fingerprint | None], *, config: FingerprintConfig,
) -> FingerprintBatch
```

Canonical equivalents live in `crates/cosmolkit/src/bulk_similarity.rs`; domain algorithms remain in the fingerprints owner. Preparation uses existing scalar `Molecule` parsing/fingerprint APIs inside ordered native scheduling, fused per record so successful molecules are dropped after fingerprinting. It need not add an unrelated general `MoleculeBatch` topological method. Bound scheduling chunks by `batch_size`, retain packed fingerprints and indexed errors, and preserve every input slot. Type errors in the Python input sequence are request errors, not silently stringified inputs.

`FingerprintBatch` exposes readonly `fingerprints`, `valid_mask`, indexed `errors`, `metadata`, and cardinality. `FingerprintInputFailure` stores index, stage (`parse`, `fingerprint`, or `missing_fingerprint`), optional actual input text, family, and the structured original parse/Morgan/topological error with source chain. Invalid records remain `None`; never convert them into empty bit vectors.

Support **all existing fields** of the supplied Morgan call type (generator settings, invariant family, subsets/ignored atoms, custom atom/bond invariants, conformer ID) and ordinary topological type (including atom subsets/invariants and density folding) by forwarding unchanged to owners. Molecule-dependent problems become per-row failures. Invalid global generator settings are validated once and fail before processing/output. Do not substitute torsion fingerprints or drop nondefault parameters.

Precomputed bits do not prove their origin. `from_fingerprints` requires an explicit caller declaration of `config`; metadata records `origin="caller_declared"`, whereas generated results record `origin="generated"`. Document that width can be checked but the producing algorithm/parameters cannot be recovered or authenticated from bits. `None` creates a structured missing-fingerprint error. Generated batches can be reused for repeated row blocks without reparsing the right axis.

Metadata exposes a JSON-compatible `to_dict()` projection with schema version 1, COSMolKit version, family, every effective parameter (including resolved count bounds, invariant mode, optional-vs-empty arrays, and density controls), parser parameters for generated inputs, origin, and row-aligned actual widths. Serialize explicit values, not debug text or only a hash; do not claim that caller-declared provenance is verified. Consumer owns cache identity/checksums.

### 3. Tiled rectangular cross similarity

Python:

```python
BulkSimilarityParams(
    *, batch_size: int = 256, tile_rows: int = 256,
    tile_cols: int = 1024, n_jobs: int | None = None,
    progress_bar: bool = False,
)

cross_similarity(
    left: FingerprintBatch, right: FingerprintBatch,
    *, params: BulkSimilarityParams | None = None,
    out: numpy.ndarray | None = None,
) -> BulkSimilarityResult

cross_similarity_smiles(
    left_smiles: Sequence[str], right_smiles: Sequence[str],
    *, config: FingerprintConfig,
    parse_params: SmilesParseParams | None = None,
    params: BulkSimilarityParams | None = None,
    out: numpy.ndarray | None = None,
) -> BulkSimilarityResult
```

The SMILES convenience path calls the same canonical preparation and cross-similarity path; no Python pair loops or duplicate chemistry. It supports the consumer's resumable rectangular row-block use directly; precomputed `FingerprintBatch` is the reusable-right-axis path.

Canonical `cross_similarity` is a cross-set module function in `cosmolkit` with the same input/configuration semantics and a synchronous typed tile sink rather than a Python ndarray:

```rust
pub fn cross_similarity(
    left: &FingerprintBatch,
    right: &FingerprintBatch,
    params: &BulkSimilarityParams,
    output: &mut dyn FnMut(&SimilarityTile) -> Result<(), BulkSimilarityError>,
) -> Result<BulkSimilaritySummary, BulkSimilarityError>;
```

The canonical summary contains shape, masks, ordered failures, both metadata values, effective execution controls, output dtype/layout/invalid-value semantics and completed tile count. `SimilarityTile` carries row/column offsets, local dimensions and row-major f32 data. The registry must explicitly record Rust tile-sink/Python ndarray as the output-transport projection of this one operation; use compiler-checked non-generic signatures, not unchecked registry exceptions. Rust/Python writing errors are explicit, never swallowed. The Python adapter may retain a sink's original `PyErr` while propagating a typed output-aborted sentinel through Rust, then re-raise the original error with partial-write context.

Concrete behavior:

- Matrix shape `(len(left), len(right))`; row `i` is left input `i`, column `j` is right input `j`. No sorting/filtering, symmetry inference, or diagonal special case.
- Output native-endian `float32`, C-contiguous row-major. Valid values equal `numpy.float32(left_fp.tanimoto(right_fp))`, in `[0,1]`. **Empty/empty = 0.0**, including diagonal; empty/nonempty = 0.0. Do not clamp, special-case identical inputs to 1, or change the scalar formula.
- Invalid-row or invalid-column pairs are **NaN**. Valid all-zero fingerprints remain valid. Masks are ordered `list[bool]` following existing batch conventions; errors retain side/index/original cause. Empty axes return exact empty shapes and masks, with no tile writes.
- Both batches must declare the same fingerprint family and full configuration. Different configurations are a request error, not a hidden conversion. Parser metadata may differ and stays visible for each side.
- Validate **all actual valid widths across both batches** before destination mutation. If widths differ, raise structured `BulkSimilarityError(kind="incompatible_widths")` containing side/index/actual widths. This applies to density-folded topological outputs: support native folding when resulting widths agree; reject heterogeneous widths rather than padding, refolding, selecting a modal width, or labelling successful chemistry invalid. The error occurs even if one axis has no comparable pairs; metadata consistency is independent of pair count. With no valid fingerprints, effective width is `None`; all existing cells become NaN.
- Positive `batch_size`, `tile_rows`, `tile_cols`, and positive explicit `n_jobs` are required, with checked dimension/offset/product arithmetic before writing. Pool construction/config errors are request-level errors. Resolve `n_jobs=None` to the established default pool and expose the effective thread count.
- Parameter/config/width/destination validation failures leave `out` unchanged. After writes begin, cancellation, Python signal, sink/borrow failure, allocation failure or external file failure may leave completed tiles; **there is no transactional rollback**. Document this for resumable consumers. Do not mark a block complete on an exception.
- `BulkSimilarityResult.scores` is exactly the supplied `out` object (including memmap identity), or a newly allocated owned ndarray if omitted; expose shape/masks/errors/metadata/controls. Never silently replace an incompatible destination. Hold its owner through completion. Caller owns flush, durability, lifetime after return, and resume bookkeeping.

### Output-buffer safety and memory bound

Prevalidate rank 2, exact shape, float32 with native byte order, writability, alignment and **C** contiguity; accept aligned writable C-contiguous views and `numpy.memmap` without requiring OWNDATA. Reject F-only arrays, negative/unsupported strides, byteswapped/unaligned/read-only/wrong-shaped outputs and shape arithmetic overflow. Empty dimensions must be tested explicitly, not inferred from nonempty contiguous rules.

Compute Rust-owned tiles while detached. The coordinator invokes the Python sink only after all work for that tile joins; reattach, revalidate shape/dtype/flags/pointer metadata, take a **fallible short-lived** rust-numpy readwrite borrow, copy rows into the checked destination offsets, drop the borrow, then detach for the next tile. No output slice/pointer crosses detached computation; no manufactured `Send` pointers; no worker invokes Python. Check signals between tiles. Copying into a file-backed destination counts as a completed tile, not a disk flush.

Caller must not access/write/resize/remap/close the destination or overlapping aliases/mappings for the operation's duration. This exclusivity is a documented contract; GIL, OWNDATA, and rust-numpy guards do **not** synchronize arbitrary external native aliases. Do not claim safety against a concurrently mutated memmap from another process. Verify exact numpy 0.29/PyO3 0.29 APIs after the environment gate, not only adjacent cached versions.

Use one reusable native scheduler context per call, in the existing `cosmolkit-batch` scheduler owner. The fingerprints owner computes scalar-equivalent row/tile scores; the facade schedules independent rows within each tile and serially commits tiles. Reuse the scalar owner kernel instead of duplicating its bit formula. One in-flight tile only. A straightforward row-collection plus flattening implementation may temporarily hold **at most two tile payloads**, explicitly bounded by `8 * min(tile_rows,N) * min(tile_cols,M)` score bytes plus `O(tile_rows)` row descriptors and bounded pool/scheduler overhead. Use fallible checked allocation where practical. Prefer reusing row/tile capacity; do not accumulate tiles or `N*M` intermediates.

Total storage additionally includes `O((N+M)*ceil(fp_size/64))` packed fingerprints, row errors/metadata and input text, at most bounded per-worker molecular preparation state, and the destination itself. With `out=None`, destination allocation is `4*N*M` bytes and is **not** bounded by tile size. With memmap, mapped/output size still is `4*N*M`; OS page cache/residency is not a guaranteed RSS bound. Document these distinctions honestly. Scores, masks and row order must be deterministic across tile sizes/jobs; timing/progress order are not promised deterministic.

## Tasks

### Pixi setup ledger (precedes original Task 2)

Before each setup task independently read `dev/policy_invariants.md`, `dev/source_reproduction_protocol.md` and the focused files named below. The following user-approved delta is binding; its tasks precede the original behavior ledger. Immediate workflow tests follow their test edits.

# Implementation Plan

## Goal
Execute the already approved MSReady, bulk-similarity and 0.6.1 plan through reproducible, automated Pixi environments and tasks, including local Conda publication and installed-artifact validation, with no `.venv` or manual environment steps.

## Scope and evidence

This is an environment/workflow delta, not an API redesign. Read in full: `dev/plans/python_msready_bulk_similarity_plan.md`, the Pixi scout report from `8dfe4f92-9eae-45eb-85df-0c1189a8860d`, and the APPROVE report from `900e567c-3e60-48c3-bda9-5d829b0af8ca`. The original public signatures, full MSReady payload preservation, native algorithms, tile/aliasing/memory contracts, feature ownership, immediate tests, full final gates, and dual artifact acceptance remain unchanged.

The latest user explicitly authorizes network access and requires Pixi with no `.venv` or manual setup. The permission gate is resolved; successful environment provisioning and baseline compilation are still required before implementation/test-writing. Do not ask again for dependency-download permission. No Git operations, remote artifact uploads, third-party dependency upgrades, or `frag_match` changes are implied. The old local MSReady worktree's historical no-network note does not override this explicit task-specific authorization; do not broadly rewrite that history.

Observed baseline failures remain evidence:
- `CARGO_NET_OFFLINE=true cargo check -p cosmolkit-py --locked --offline`: exit 101, missing locked `serde 1.0.229`.
- `CARGO_NET_OFFLINE=true pixi publish --offline --path pixi.toml --target-dir /tmp/cosmolkit-pixi-dist`: exit 1, build-environment run-export amendment could not use the uncached package layer.

Focused primary reads: `pixi.toml`, root `pyproject.toml`, `python/DEV.md`, `dev/README.md`, root Cargo package/profile definitions, and repository organization rules. No Rust toolchain file was found by the focused file search. Current package host dependencies are not a usable dev environment; root tasks/dependencies are empty and no root `pixi.lock` exists.

### Verified Pixi command evidence

Supervisor inspected installed **Pixi 0.83.0** CLI help:
- `pixi publish --path pixi.toml --target-dir PATH` builds and copies locally. `--target-channel` with a remote URL uploads and is not part of this task.
- Existing destination artifacts are skipped by default; `--force` overwrites and `--no-skip-existing` is available. Use a fresh staging destination or explicit overwrite, never accidentally test a skipped old artifact.
- `pixi add --manifest-path MANIFEST /absolute/package.conda` explicitly supports local `.conda`/`.tar.bz2` archive specifications. This is distinct from a source dependency's `--path` flag.
- `pixi run` resolves/installs automatically; `--locked` requires an up-to-date lock, while `--frozen` installs the lock without checking source manifest updates.
- `pixi add --pypi` accepts PEP 508 requirements, including a documented `name @ file://absolute/path` example. Official manifest documentation at https://pixi.sh/latest/reference/pixi_manifest/ supports direct wheel URLs and filesystem channels.

Local archive installation is a supported CLI contract, not an invented `pixi install artifact` command. The exact local-wheel combination still needs a real installation smoke test; treat that as ordinary implementation validation, not another permission/design blocker.

## Tasks

Before **each** real task below, independently read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus the named focused files. Insert these read/action pairs into the dedicated plan before its current environment step. If workflow tests are added, run them as the immediately following real task after the required read. One writer performs the setup and then continues the original implementation plan; do not stop after setup unless a genuine blocker remains.

1. **Amend the dedicated plan's environment contract and status.**
   - File: `dev/plans/python_msready_bulk_similarity_plan.md`.
   - Changes: record network authorization, the Pixi-only user override, both observed offline failures, and the existing design APPROVE. Replace Task 1's uv/`.venv` bootstrap and acceptance with Tasks 2–5 below. Replace `.venv`/uv validation commands with the Pixi task commands in this delta; change Task 13's Conda builder to local `pixi publish`. Preserve all original behavioral tasks, feature gates, read steps and test requirements. Keep history as history rather than deleting failed checks. Renumber the executable ledger to add the setup/read/validation steps; do not mark unexecuted steps complete.
   - Acceptance: no active `.venv` or `uv sync` dependency remains in this task's execution path; no API or validation requirement is weakened. Existing plan approval need not be reopened because this is an authorized build-environment transport change, not a consequential API change.

2. **Declare and lock a tools-only Pixi development environment.**
   - Files: `pixi.toml`, new `pixi.lock`; read root `pyproject.toml`, `python/pyproject.toml`, `.github/workflows/features.yml`, and actual test/docs imports as needed.
   - Changes: add a named `dev` environment and its tool feature with Python **3.12**, a working Rust 2024 compiler/Cargo/rustfmt and required native linker/build tools. Mirror the current root development group's requirements: NumPy `>=2.1,<3`, maturin `>=1.9.4,<2`, pytest `>=8`, basedpyright `>=1.31`, Sphinx `>=8`, furo `>=2024.8.6`, sphinx-sitemap `>=2.9`, RDKit `==2026.3.1`, gemmi `==0.7.5`, and epam-indigo `>=1.45`. Prefer one manager per Python distribution; use Pixi PyPI dependencies where necessary to preserve those requirements rather than silently changing oracle versions to an available Conda package. Use the existing channels and Linux platform; do not expand platforms as incidental work. Resolve once, retain the root Pixi lock, and then use locked task runs. Verify package names/tool availability during resolution rather than assuming a Rust package supplies rustfmt or a C linker.
   - Keep `[package.host-dependencies]` and `[package.run-dependencies]` as package-build/runtime declarations. Do not put the source COSMolKit package into the tools-only dev environment: provisioning must not require building the project before build tools or stub generation are available.
   - Do not introduce a root `.venv`, invoke `uv sync`, or require users to activate an environment. A build backend may use uv internally inside its Pixi-managed isolated host; that is not a user-managed `.venv` workflow.
   - Acceptance: `pixi run -e dev python --version`, tool imports/versions and Rust tool versions succeed; root lock records tool resolution. Capture Cargo registry `(name, version, checksum)` tuples before fetching and verify no third-party changes afterward. Network fetches of the locked graph are authorized. If a specified version is unavailable, report the exact resolution failure; do not bulk-update dependencies.

3. **Implement a small automated artifact workflow with supported Pixi installation.**
   - Files: new `dev/tools/python_package_workflow.py`, task entries in `pixi.toml`; a focused development-tool test next to existing development-tool tests, or `dev/tools/tests/test_python_package_workflow.py` if no established location exists. This helper is tooling, not chemistry and not a new crate.
   - Changes: implement explicit subcommands for local Conda build, wheel build, installed-artifact tests, docs/types/examples and the aggregate checks. Use argument-vector subprocess calls with checked return codes; no shell command concatenation, manual activation or global installation. All Python/build tools execute in Pixi environments. Allow pytest target arguments to flow through so immediate focused tests can run without requiring the entire suite. Use root-anchored source/fixture paths, temporary/hash-addressed workspaces under ignored `.pixi/` storage, and logs/receipts outside source data. Never search for 'the newest matching' stale package.
   - **Conda build:** invoke `pixi publish --path <absolute root pixi.toml> --target-dir <fresh staging directory>`; a fresh destination avoids default skip behavior. Identify the resulting artifact by package metadata, require exactly the expected package/version/platform, hash it, and retain a receipt with its exact path. Copy/promote to the documented local output directory only after successful build. A repeat build must rebuild or use Pixi's valid source-aware cache, not accept an old same-name artifact by filename alone.
   - **Conda test install:** generate a tools/runtime-only Pixi workspace for tests at `.pixi/artifact-tests/conda/<artifact-sha256>/` (or equivalent ignored path). Include Python 3.12, pytest and actual suite dependencies, but no source COSMolKit/path dependency. Install the exact absolute archive with the verified command `pixi add --manifest-path <generated manifest> <absolute artifact.conda>`. Retain that workspace's lock and archive hash receipt. Run all imports/tests through `pixi run --manifest-path <generated manifest> --locked ...`. A distinct hash workspace prevents same-version stale installation/cache ambiguity. Do not use `pixi reinstall` as an unverified freshness mechanism.
   - **Wheel build:** invoke maturin from the root `dev` environment with the original `--release --manifest-path python/Cargo.toml --features release-abi3-py39` contract and a fresh output directory. A dev-test-profile wheel may be used for fast iteration only; it does not replace the final release wheel.
   - **Wheel test install:** generate a separate hash-addressed Pixi tools/test workspace and try the supported PEP 508 transport `pixi add --manifest-path <generated manifest> --pypi 'cosmolkit @ file:///absolute/exact.whl'`. Verify this actual local-wheel install during setup. If this transport is unsupported by installed Pixi, the narrow allowed fallback is an automated `pixi run` invocation of `python -m pip install --no-deps <exact wheel>` **inside that disposable Pixi-owned workspace only**, with pip declared in its environment and the wheel hash recorded/checked. This is an installation-transport fallback, not a chemistry/parameter/dependency fallback; expose it in docs and never make it a manual user step. Do not mutate a user's global Python or `frag_match` environment.
   - Resolve each artifact environment from the same declared test-tool constraints, seed/reuse a compatible tool-only lock where supported, and retain the resulting exact lock. Do not hard-code today's interpreter paths; ask Pixi to run commands. No source-package dependency in the bootstrap env and no recursive task invocation from package build hooks.
   - Before testing, assert `cosmolkit.__file__` is inside the selected artifact environment and does not resolve to source, assert `importlib.metadata.version('cosmolkit')` and runtime version agree, and record Python/NumPy versions. Tests run from the generated workspace with absolute test paths; preserve fixture anchoring, not source import shadowing. Clear inherited source-specific `PYTHONPATH` for artifact validation without changing caller files. Export `PYO3_PYTHON` to the current Pixi interpreter where Cargo/stub generation needs it; verify the actual interpreter rather than relying on PATH coincidence.
   - Acceptance: immediate helper unit tests cover command construction, path quoting, failed subprocess propagation, fresh artifact selection, metadata/hash mismatch rejection and no-upload destination; then actual baseline Conda and wheel installs prove the two transports. No manual environment/package-install steps appear in normal usage.

4. **Expose stable Pixi tasks with automatic prerequisites.**
   - File: `pixi.toml`; implementation in `dev/tools/python_package_workflow.py` where task graphs alone cannot carry the exact artifact path.
   - Changes: provide the following named tasks in the `dev` environment. Names are proposed user-facing task names, not claims that they already exist:

     | Command | Automatic behavior |
     |---|---|
     | `pixi run -e dev build-conda` | local `pixi publish`, exact artifact receipt, no upload |
     | `pixi run -e dev test-python [pytest args...]` | fresh local Conda build/install, import identity check, requested tests; defaults to `python/tests` |
     | `pixi run -e dev build-wheel` | release wheel via Pixi-hosted maturin |
     | `pixi run -e dev test-wheel [pytest args...]` | fresh exact wheel install and requested tests in separate Pixi environment |
     | `pixi run -e dev stubs` | prescribed Cargo stub generation using Pixi Python, never hand editing |
     | `pixi run -e dev docs` | fresh installed extension plus strict Sphinx invocation |
     | `pixi run -e dev typecheck` | generated stubs/current extension, basedpyright tests/examples |
     | `pixi run -e dev examples` | fresh artifact and both runnable examples |
     | `pixi run -e dev check` | all mandatory Rust, feature, Python, stubs, docs/types/examples and both artifact gates |

   - Task ordering must be explicit, not an unordered dependency list: generated stubs before the artifact that must contain them; build before exact installation; import guard before tests. The helper can perform this order and share one freshly built artifact across multiple checks in an aggregate call. Do not rebuild once per individual test case. Changing Rust bindings always invalidates the prior artifact for the next targeted test command.
   - `pixi publish --path pixi.toml --target-dir <local directory>` remains a valid direct one-command Conda build without dev-env activation or a preceding manual stub command. Ensure shipped/generated stubs are current in the completed source tree; the full `check` task verifies generation. Do not add a build-time source generator that recursively provisions the dev environment.
   - Acceptance: run each task from an unactivated shell. `test-python` and `check` automatically provision required environments and build/install exactly what they test. Output clearly distinguishes build from upload and names artifact/log paths. Do not add a misleading custom `publish` task that shadows the actual Pixi subcommand.

5. **Open the baseline gate using Pixi, then continue the approved implementation.**
   - Files: dedicated plan and retained validation receipts only, except ordinary in-scope setup corrections.
   - Actions: fetch the existing locked Cargo graph via the Pixi dev environment; run `pixi run -e dev cargo check -p cosmolkit-py --locked`; inspect required numpy 0.29/PyO3 0.29 buffer APIs now available. Run an existing focused Python test through the fresh installed Conda task and perform a baseline wheel import/test. Record actual errors without weakening gates. Once focused validation works, continue original Task 2 version/feature alignment and Tasks 3–13 through the sole writer. Do not stop merely because setup completed.
   - Immediate Python validation replacements are `pixi run -e dev test-python python/tests/test_msready.py` and `... test-python python/tests/test_bulk_similarity.py`; these must build/install the updated extension first. Run the relevant existing fingerprint baseline similarly. Rust commands retain their flags/targets, prefixed by `pixi run -e dev`.
   - Acceptance: the gate is opened by actual successful focused tooling/build tests, not merely network permission. Any unrecoverable download, solver or baseline failure is reported with exact commands, not replaced by a lower dependency version or a false pass.

6. **Replace only the environment portions of validation and documentation.**
   - Files: dedicated implementation plan, `python/DEV.md`, `dev/README.md` pre-commit command block; the Python tooling bullet in `AGENTS.md` only as needed to make the user's explicit no-`.venv` workflow consistent. Preserve its local-only no-stage/commit warning. Do not rewrite architecture, old plan histories or unrelated CI by default.
   - Changes: document Pixi minimum/tested CLI version, the one-command tasks above, local output destinations, first-run dependency downloads, the locked repeat-run behavior, exact artifact provenance, and the direct local `pixi publish` path. Remove canonical manual `.venv` instructions for this workflow rather than retaining them as required prerequisites. Explain that build-host Python/maturin dependencies differ from the tools environment. Fix version mismatch documentation when original Task 2 changes package identity to 0.6.1.
   - Preserve the complete required validation set: scheduler and fingerprint owner tests; MSReady/bulk/feature/contract tests; minimal feature combinations; stubs; freshly built Python focused/full tests; basedpyright; strict Sphinx `-W --keep-going -E`; examples; fmt; strict facade checks/tests; **unexcluded** release workspace; specified dev-test precommit exclusions only; every applicable existing feature-matrix run step; privacy/core gates if touched. Run feature commands from the actual workflow rather than maintaining a stale reduced list.
   - Replace `pixi run -e dev check` with validation of the Pixi manifest/lock and tool environment. Root dev-group oracle pins remain represented; do not use this tooling migration as permission to change Cargo registry dependencies or lose parity prerequisites.
   - Acceptance: a reader can build and validate with Pixi alone. No required user action is an activation, `pip install`, `.venv` creation, hand-written local channel, artifact copying or cache cleanup.

7. **Validate packaged APIs, repeatability and 0.6.1 end to end.**
   - Files: artifact receipts and plan validation record; packaging helper regression coverage.
   - Actions: after implementation, run `pixi run -e dev check`, fix in-scope failures and rerun affected tests immediately. Inspect Conda `info/index.json`, wheel METADATA, installed distribution version and actual runtime `__version__`, all 0.6.1. Prove MSReady and bulk APIs/features from both artifact environments, not only a dev build. Check both dtype/memmap tests and runnable examples there. Run tasks twice without manual intervention and verify artifact freshness/hash receipts; test bootstrap from a fresh disposable Pixi environment location rather than destructively removing an existing environment. Capture exact lock/tool versions, commands/exits/test counts and logs.
   - Acceptance: local Conda build is a single Pixi command; full setup/build/install/test is an automated Pixi task; both final artifact formats have consistent version/capabilities. No remote package upload, Git operation, `.venv`, manual install or `frag_match` change occurred. Do not claim all supported Python/NumPy versions from the single baseline environment; retain the original supported-version smoke check requirement.

## Files to Modify

- `dev/plans/python_msready_bulk_similarity_plan.md` — network approval, Pixi bootstrap/tasks, command replacements and exact execution evidence; preserve approved APIs.
- `pixi.toml` — tools-only named dev environment, dependency declarations and automatic tasks; preserve package build/run separation, later apply already authorized 0.6.1.
- `python/DEV.md` — canonical Pixi build/test/package commands and no manual setup.
- `dev/README.md` — equivalent Pixi pre-commit commands without weakening checks.
- `AGENTS.md` — narrowly align Python tooling commands if needed under explicit user authorization; no broad rule changes.
- Original implementation-plan files remain required; this delta does not replace their scope.

## New Files

- `pixi.lock` — resolved reproducible tool environments; no generated artifact env paths committed into the root lock.
- `dev/tools/python_package_workflow.py` — automated local build, exact-artifact installation, provenance and validation orchestration.
- `dev/tools/tests/test_python_package_workflow.py` or the existing development-tool test location — immediate workflow regressions.
- Generated ignored `.pixi/artifact-tests/<format>/<sha256>/` manifests/locks and local receipts are run artifacts, not source files to stage.

## Dependencies

Setup tasks precede original implementation Task 2. Installed-artifact test workspaces depend on a completed artifact; the root dev environment does **not**, preventing a build/provision cycle. The helper must know the exact artifact hash before selecting its test workspace. Existing feature/API contracts and oracle verdict remain authoritative. Only one writer edits/setup/builds this worktree at a time.

## Risks

- Fresh Pixi resolution may expose unavailable exact parity-tool versions or native build prerequisites. Preserve pins and report specific blockers; network authorization is not dependency-upgrade authorization.
- The local-wheel PEP 508 combination has documentation/CLI evidence but not a real install yet; verify it early. The explicitly automated disposable-environment pip transport is acceptable if necessary and must be disclosed, not disguised as a Pixi-lock-managed wheel.
- Pixi publish can skip an existing destination artifact. Fresh staging plus metadata/hash receipts and hash-specific test workspaces prevent accidentally testing an old 0.6.1 binary.
- Build backend and development environments differ. Do not rely on tools from one being available in the other, or recursively make package builds depend on source-package installation.
- Root tool locks and artifact-test locks must not accidentally capture transient absolute workspace paths as committed source state. Build receipts may contain such paths outside source control.
- Full suite tests may assume repository-relative resources. Keep resources explicitly anchored and use import identity guards rather than weakening artifact isolation or skipping tests.
- This change does not relax remaining identifier thread-safety, exact NumPy/PyO3 safety, full projection breadth, memory or final workspace validation risks from the approved plan.



2. **Align package identity and enable the Python capability.**
   - Files: root `Cargo.toml`, `python/Cargo.toml`, `python/pyproject.toml`, `pixi.toml`, workspace-local `Cargo.toml` path requirements, `Cargo.lock`, lock metadata affected by package identity, `python/DEV.md`.
   - Changes: set workspace and Python package versions to 0.6.1 so `ck::version()` and Python `__version__` agree; set wheel/Conda version 0.6.1. Update only requirements for local packages whose versions changed; leave independently versioned packages unchanged unless their dependency requirement must move. Do not blindly bump third-party or unrelated package versions. Defer adding `features=["cap-msready"]` to the Python `cosmolkit` dependency until the complete Task 5 projections exist (see ordering correction below); then editable, wheel, Conda and `--no-default-features --features dev-stub` paths all have it. Rust default/full/core/bundle memberships remain unchanged.
   - Acceptance: capture registry-package name/version/checksum tuples before refreshing locks; assert they are unchanged afterward. Verify Cargo metadata/local dependencies, Python/Conda manifest identity and compiled `__version__`. Add a narrow version consistency regression and immediately run it after rebuilding the extension; add final artifact checks in Task 13.

3. **Implement reusable bounded scheduling without chemistry ownership.**
   - Files: `crates/cosmolkit-batch/src/scheduler.rs`, `crates/cosmolkit-batch/src/lib.rs`.
   - Changes: add a narrow reusable internal-consumer executor for selected/default pool, thread count and ordered indexed jobs. Reuse it from existing `run_indexed` without changing existing progress/error semantics; new bulk paths retain one executor per call. Keep it out of the canonical user API unless actually necessary.
   - Acceptance: unit tests for order with varied completion order, empty work, jobs=0, jobs=1/multiple/default and reuse across successive tiles. Specific batch-owner scheduler tests run immediately. No unbounded job/tile queue or nested pools.

4. **Implement the complete native MSReady text/batch facade and contract registration.**
   - Files: `crates/cosmolkit/src/msready.rs`, `src/lib.rs`, `src/binding_contract/registry.rs`, `tests/msready.rs`, `tests/feature_selection.rs` and existing binding-contract test location discovered by focused read.
   - Changes: add direct text forwarder, batch parameter/result/record vocabulary and ordered batch calls; register real signatures/types/features and all nested value accessors that will be exposed. Preserve owner failure values. Add canonical tests against direct owner/native scalar behavior and established fixtures. Focused review of transitive identifier state must precede enabling parallel execution; any genuine shared-state defect is fixed in its owner within scope or escalated, not papered over by claiming parallelism.
   - Acceptance: scalar/text and batch match native result payloads; mixed invalid inputs never drop rows; no-eligible is success; shared/per-input parameter alignment; both thread settings; source-vs-archival text; edit/match limits and zero-input controls. Feature tests prove `cap-msready` alone text availability, batch requires `cap-batch`, Rust default/full alone still do not expose MSReady. Run relevant MSReady/feature/contract tests immediately.

5. **Implement complete Python MSReady and detached mapping projections.**
   - Files: new `python/src/canonical_msready.rs`, new `python/src/canonical_mapping_values.rs`, `python/src/lib.rs`, `python/src/drawing_binding.rs`; reuse existing detached/property/atom/group wrappers rather than rewrite them; new `python/tests/test_msready.py`.
   - Changes: project the full contract above, including scalar exception and per-row exception objects, all nested payloads, bytes, topology/property snapshots, mapping directions, params and execution controls. Register module exports and stub annotations, then add `features=["cap-msready"]` to the Python `cosmolkit` dependency before immediate focused validation. Release the GIL for native scalar/batch work; callback-free workers only.
   - Acceptance: build extension then immediately run `test_msready.py`. Test empty/mixed/invalid batches, every represented union variant reachable by established fixtures, multiple products and multiplicity, exclusions and no-eligible, isotope/stereo semantics, provenance/mapping and original preservation, structured failure/location/evidence, native limit behavior, per-input metadata, ordering/jobs, and read-only detached storage. Do not make unsupported fixture expectations up: use owner fixtures and observed native results. Generate stubs through the generator before type checking these tests.

6. **Implement the packed Tanimoto row/tile kernel in its domain owner.**
   - Files: `crates/cosmolkit-fingerprints/src/similarity.rs` and public owner export file only if needed.
   - Changes: add a narrow bounded row/tile scoring helper over packed optional fingerprints with explicit destination length and width validation. Delegate valid pairs to the existing scalar kernel or one existing shared kernel, preserving source anchors rather than copying a second implementation. Generic tiling/scheduling is Native composition, not a claim of RDKit matrix parity.
   - Acceptance: private owner tests immediately cover valid scores equal to scalar f64-to-f32 conversion, empty/empty=0, unequal widths, None/NaN, non-word-multiple bit widths, rectangular rows and zero lengths. Run `cargo test -p cosmolkit-fingerprints --release` with the most-specific new filter first, then affected owner suite.

7. **Implement ordered explicit fingerprint batches and readable metadata.**
   - Files: new `crates/cosmolkit/src/bulk_similarity.rs`, `src/lib.rs`, `src/binding_contract/registry.rs`, new `crates/cosmolkit/tests/bulk_similarity.rs`.
   - Changes: add config, batch/row-error/metadata and preparation APIs; fully forward existing Morgan/ordinary-topological parameter types. Fuse parse/fingerprint per row in bounded chunks through canonical scalar APIs; no domain crate receives live Molecule. Validate global parameters via existing owner validation helpers; if a needed helper is private, add a narrow owner validation entrypoint rather than duplicate a list of allowed parameters. Precomputed input requires caller-declared config. Register canonical types/callables before projection.
   - Acceptance: immediate facade tests for both algorithms' complete parameter forwarding (including nondefaults, subsets/custom invariants and density controls), owner errors, row alignment, empty input, jobs/batch controls, metadata defaults/effective values and caller-declared provenance. No ordinary-topological/torsion confusion. Report any genuinely unsupported owner parameter rather than substitute it.

8. **Implement the native rectangular cross-similarity coordinator and sink contract.**
   - Files: `crates/cosmolkit/src/bulk_similarity.rs`, `src/binding_contract/registry.rs`, `tests/bulk_similarity.rs`.
   - Changes: validate both batches, configuration/widths and execution controls; compute one ordered tile at a time through the owner helper and reusable scheduler; synchronously invoke sink; return complete summary and typed global/sink failures with completion context. Use checked arithmetic and bounded allocation; no full matrix intermediate.
   - Acceptance: immediate native tests compare all valid cells to scalar for both algorithms, rectangular/empty/all-invalid matrices, awkward tile edges, equal and unequal configurations/widths, density-folded mixed widths, jobs/tile determinism, sink failure and no-write-before-validation. Instrument test-only maximum in-flight/payload counts (not a public bridge) to enforce the declared tile bound. Verify no new molecule runtime/operation access.

9. **Implement Python configuration/results and validated ndarray/memmap output.**
   - Files: new `python/src/canonical_bulk_similarity.rs`, `python/src/lib.rs`, `python/src/drawing_binding.rs`, new `python/tests/test_bulk_similarity.py`.
   - Changes: frozen config/batch/error/metadata/controls/summary projections and the two functions; native-only score work; safe attached per-tile sink with fallible borrowing and no destination pointer across detach. Preserve supplied out identity; metadata to_dict contains only explicit JSON-compatible values. Handle Python sink exceptions/signals without losing failure context or claiming rollback.
   - Acceptance: freshly build extension and immediately run focused tests: both fingerprints; raw precomputed and SMILES paths; scalar f32 oracle; rectangular matrices; row order and errors; zero axes; invalid/all-invalid; zero-popcount fingerprints; density-width mismatch; incompatible config; tiles 1x1 and edge fragments; jobs=1/2/default; positive-control validation; exact out identity and untouched sentinel destination on prevalidation errors; dtype/F-order/strides/read-only/unaligned/byteswapped rejection; accepted contiguous slice; actual `numpy.memmap` flush/reopen persistence. Include multiple successive resumable row blocks to the same file-backed destination and metadata JSON roundtrip. Test bounded scratch with native instrumentation plus a documented moderately large memmap smoke test, not a fragile promise based solely on RSS.

10. **Generate stubs and expose readable public documentation.**
    - Files: generated `python/cosmolkit.pyi`, `python/src/bin/stub_gen.rs` only if existing exporter needs explicit registrations, new `python/docs/source/msready.rst`, new `python/docs/source/bulk_similarity.rst`, docs toctree at its actual existing index, `python/DEV.md`, `crates/cosmolkit/README.md` as appropriate.
    - Changes: run the prescribed stub generator, never hand-edit generated stubs. Document exact signatures, fields/variants/limits, Native MSReady component retention/deduplication/isotope preservation/stereo removal/no general carbon filter, no application-specific product selection, and no claim of RDKit workflow equivalence. Document Morgan/topological parameter semantics, explicit call options and folding, lack of asserted RDKit bit identity, output/memory/aliasing/partial-write/flush semantics, feature/build steps and 0.6.1 alignment.
    - Acceptance: every public export is importable and has correct generated types/defaults; metadata example includes schema/package/fingerprint parameters; docs distinguish delivered projection from historical registry declarations. Sphinx and type checks run with recorded results.

11. **Add runnable, native-only-pair-loop examples.**
    - Files: new `python/examples/msready.py`, new `python/examples/bulk_similarity.py`.
    - Changes: demonstrate scalar and ordered multi-product/no-eligible/error outcomes without filtering; explicit Morgan and topological configs; reusable right fingerprint batch; in-memory rectangular output; caller-owned memmap row slices and JSON metadata. Row-block iteration is allowed; no nested Python loops over fingerprint pairs. Use caller-selected output path or TemporaryDirectory, never a fixed production cache.
    - Acceptance: execute both with the freshly built extension, check file-backed results reopen and demonstrate consumer-owned resume bookkeeping without implementing checksums/cache policy.

12. **Run complete integration, feature, documentation and privacy checks.**
    - Files: no unrelated edits; retain logs in managed artifacts and progress in the dedicated plan.
    - Changes: run commands below, fixing in-scope problems and rerunning targeted checks immediately after fixes. Run feature availability tests with explicit affected leaves so cfg gates do not hide coverage.
    - Acceptance: exact results, no silent exclusions, zero-match/ignored suites not passes. New paths need `cap-msready`, `cap-batch`, `cap-fingerprints`, `cap-smiles` in minimal feature tests; Rust `full` still omits MSReady. If the implementation touches runtime/operation visibility, additionally run `migration_run_privacy`; never weaken it. No core changes are planned; if needed in-scope, run mandatory core checks/release tests.

13. **Build and inspect both distributable artifact formats locally.**
    - Files: artifacts under documented ignored/local output directories, not source corpora.
    - Changes: build the wheel and Conda package using exact repository build instructions. Inspect wheel METADATA, Conda `info/index.json`, embedded distribution metadata and extension `__version__` as 0.6.1; test artifact installs in temporary isolated environments, not `frag_match`. Run focused MSReady/bulk tests or equivalent installed-artifact smoke tests from outside the source tree. Do not publish.
    - Acceptance: both artifact identities and actual import versions agree; both contain APIs and required dependencies/features. Record remaining platform/tool/cache blockers honestly; metadata-only edits are not proof a package works.

## Executable ledger

The persisted plan must include the contract above and the following one-action, one-line steps. Each Read line reloads policy/source requirements, no-Git rules, artifact/completion criteria and the referenced task's focused reading; it is not satisfied by this planning run. `Run Task X validation` means the exact immediate commands/tests listed in that task, rebuilding the extension where required.

Step 1 [x]: Read governing plan, policy, source protocol and Pixi delta; network authorization recorded.
Step 2 [x]: Amend plan environment gate and declare tools-only Pixi dev environment; lock resolution and baseline builds recorded below.
Step 3 [x]: Read policy/source protocol and workflow/build/test entrypoints.
Step 4 [x]: Implement automated exact-artifact workflow with focused unit tests.
Step 5 [x]: Read policy/source protocol and workflow test entrypoints.
Step 6 [x]: Immediately run workflow unit tests.
Step 7 [x]: Read policy/source protocol and Pixi task configuration.
Step 8 [x]: Expose ordered Pixi tasks and test baseline Conda/wheel artifact installations and fingerprint tests.
Step 9 [x]: Read policy/source protocol and baseline validation entrypoints.
Step 10 [x]: Run Pixi baseline gate, document results, then continue original behavior tasks.
Step 11 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 2 files to reload the required rules and completion criteria.
Step 12 [x]: Implement Task 2 version alignment with its narrow regression coverage; capability flag moved to Task 5 by the approved ordering correction.
Step 13 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 2 validation entrypoints to reload the required rules and completion criteria.
Step 14 [x]: Run Task 2 validation.
Step 15 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 3 scheduler files to reload the required rules and completion criteria.
Step 16 [x]: Implement Task 3 reusable bounded scheduling with its unit coverage.
Step 17 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 3 validation entrypoints to reload the required rules and completion criteria.
Step 18 [x]: Run Task 3 validation.
Step 19 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 4 facade/owner/registration/identifier sources to reload the required rules and completion criteria.
Step 20 [x]: Implement Task 4 complete canonical MSReady text/batch behavior with its regression coverage.
Step 21 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 4 validation entrypoints to reload the required rules and completion criteria.
Step 22 [x]: Run Task 4 validation.
Step 23 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 5 projection patterns to reload the required rules and completion criteria.
Step 24 [x]: Implement Task 5 complete Python MSReady projection with its built-extension regression coverage.
Step 25 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 5 build/test entrypoints to reload the required rules and completion criteria.
Step 26 [x]: Run Task 5 validation.
Step 27 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 6 scalar/source/packed-value implementation to reload the required rules and completion criteria.
Step 28 [x]: Implement Task 6 bounded owner similarity helper with its unit coverage.
Step 29 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 6 validation entrypoints to reload the required rules and completion criteria.
Step 30 [x]: Run Task 6 validation.
Step 31 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 7 parameter/owner/facade/registration sources to reload the required rules and completion criteria.
Step 32 [x]: Implement Task 7 fingerprint batches and effective metadata with their regression coverage.
Step 33 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 7 validation entrypoints to reload the required rules and completion criteria.
Step 34 [x]: Run Task 7 validation.
Step 35 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 8 scheduler/kernel/sink sources to reload the required rules and completion criteria.
Step 36 [x]: Implement Task 8 complete rectangular coordinator with its regression coverage.
Step 37 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 8 validation entrypoints to reload the required rules and completion criteria.
Step 38 [x]: Run Task 8 validation.
Step 39 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus exact-version numpy/PyO3 APIs and Task 9 projection patterns to reload the required rules and completion criteria.
Step 40 [x]: Implement Task 9 Python matrix/destination projection with its built-extension regression coverage.
Step 41 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 9 build/test entrypoints to reload the required rules and completion criteria.
Step 42 [x]: Run Task 9 validation.
Step 43 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 10 generator/documentation sources to reload the required rules and completion criteria.
Step 44 [x]: Implement Task 10 generated stubs and accurate public documentation.
Step 45 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 10 validation entrypoints to reload the required rules and completion criteria.
Step 46 [ ]: Run Task 10 validation.
Step 47 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 11 example conventions to reload the required rules and completion criteria.
Step 48 [x]: Implement Task 11 complete runnable examples.
Step 49 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 11 entrypoints to reload the required rules and completion criteria.
Step 50 [x]: Run Task 11 examples.
Step 51 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 12 current mandatory validation instructions to reload the required rules and completion criteria.
Step 52 [ ]: Run Task 12 complete integration gates.
Step 53 [x]: Read `dev/policy_invariants.md` and `dev/source_reproduction_protocol.md` plus Task 13 packaging instructions to reload the required rules and completion criteria.
Step 54 [x]: Run Task 13 local artifact build/install/inspection validation.

## Validation commands and evidence

Freeze the affected features/targets before any prescribed validation runner; none is imposed merely because an old unrelated plan used one. After Rust edits run `cargo fmt --all`. New filters must return actual nonzero test counts; keep commands/exits/counts/log paths. Minimum commands (plus the new focused filters at their immediate steps):

```text
cargo test -p cosmolkit-batch --release scheduler
cargo test -p cosmolkit-fingerprints --release <new-similarity-filter>
cargo test -p cosmolkit-fingerprints --release
cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict --test msready
cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict --test bulk_similarity
cargo test -p cosmolkit --release --no-default-features --features cap-msready,cap-batch,cap-fingerprints,cap-smiles,op-contracts-strict --test bulk_similarity
cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict --test feature_selection
cargo run -p cosmolkit-py --no-default-features --features dev-stub --bin stub_gen
pixi run -e dev test-python python/tests
pixi run -e dev test-python python/tests/test_msready.py
pixi run -e dev test-python python/tests/test_bulk_similarity.py
pixi run -e dev test-python python/tests
pixi run -e dev typecheck
pixi run -e dev python -m sphinx -W --keep-going -E -b html python/docs/source python/docs/build/html
pixi run -e dev examples
pixi run -e dev examples
cargo fmt --all --check
cargo check -p cosmolkit --features cap-msready,op-contracts-strict
cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict
cargo test --workspace --release --features cosmolkit/op-contracts-strict,cosmolkit/cap-msready
pixi run -e dev check
cargo test --workspace --locked --profile dev-test --no-fail-fast --exclude cosmolkit-parity-tests --exclude cosmolkit-parity-tests-fixed --features cosmolkit/op-contracts-strict,cosmolkit/cap-msready
pixi run -e dev maturin build --release --manifest-path python/Cargo.toml --features release-abi3-py39 --out python/dist
pixi publish --path pixi.toml --target-dir /tmp/cosmolkit-pixi-dist
```

Also execute the applicable binding-contract tests and all existing `.github/workflows/features.yml` feature-matrix run steps required by `dev/README.md`; obtain exact names from a focused read, not a guessed test target. Minimal MSReady feature tests must cover no-default, full-only, cap-msready-only, and cap-msready+cap-batch. Run `cargo test -p cosmolkit --release --test migration_run_privacy` if operation integration/visibility is touched. Run core `cargo check` and release tests if core changes become necessary. Final release workspace must remain unexcluded; the listed precommit exclusions do not authorize final exclusions.

Immediately rebuild before any Python test of changed Rust bindings. Use installed extension tests, not source-only mocks. Run a supported NumPy-version check within the declared range using available/authorized inputs, including the actual runtime used to build; do not claim a full Python/NumPy support matrix from one environment. Baseline/environment failures and preexisting failures must be distinguished from new regressions and never reported as a pass.

## Files to Modify

- `Cargo.toml`, `python/Cargo.toml`, `python/pyproject.toml`, `pixi.toml`, `Cargo.lock`, relevant local-package path requirements in workspace member `Cargo.toml` files and necessary package-identity lock metadata — coherent 0.6.1 and Python capability inclusion; no third-party upgrades.
- `crates/cosmolkit-batch/src/{scheduler.rs,lib.rs}` — reusable bounded ordered executor and private tests.
- `crates/cosmolkit-fingerprints/src/similarity.rs` and its existing export module if required — scalar-equivalent packed bounded helper and tests.
- `crates/cosmolkit/src/{msready.rs,lib.rs,binding_contract/registry.rs}` — text/batch facade, public registrations/reexports and bulk wiring.
- `crates/cosmolkit/tests/{msready.rs,feature_selection.rs}` and the existing binding-contract test file — feature/canonical contract regressions.
- `python/src/{lib.rs,drawing_binding.rs}` — module/method registration and MSReady methods.
- `python/src/bin/stub_gen.rs` only if its current explicit exporter needs updates; generated `python/cosmolkit.pyi` through the tool only.
- `python/DEV.md`, relevant docs index, `crates/cosmolkit/README.md` — delivered APIs/builds/version semantics.
- Existing owner parameter validation or identifier files only if a demonstrated narrow reusable-validation/thread-safety issue requires it; do not preemptively broaden chemistry or modify normative architecture.

## New Files

- `dev/plans/python_msready_bulk_similarity_plan.md` — approved dedicated execution and acceptance ledger.
- `crates/cosmolkit/src/bulk_similarity.rs` — explicit configuration, packed batches/metadata/errors and native tile orchestration.
- `crates/cosmolkit/tests/bulk_similarity.rs` — canonical batch/tile behavior regressions.
- `python/src/canonical_msready.rs` — full native MSReady projection.
- `python/src/canonical_mapping_values.rs` — readonly existing canonical atom/bond/topology mappings.
- `python/src/canonical_bulk_similarity.rs` — explicit fingerprint-batch/result projection and NumPy output transport.
- `python/tests/test_msready.py`, `python/tests/test_bulk_similarity.py` and a narrow version test if no existing version test can be extended — actual extension validation.
- `python/docs/source/msready.rst`, `python/docs/source/bulk_similarity.rst` — public documentation.
- `python/examples/msready.py`, `python/examples/bulk_similarity.py` — runnable behavior and file-backed row-block examples.

## Dependencies and non-goals

Environment gate precedes implementation; oracle approval precedes persisting/executing this plan. Scheduling precedes batch facade and tiled coordinator. Canonical registration/type definitions precede projection; owner scoring precedes facade orchestration; complete Rust/Python behavior precedes generated stubs/docs/artifact validation. Each test edit has its immediate targeted run. Only one writer touches this shared checkout.

No new chemistry profile, general carbon filter, first/largest-product policy, automatic fingerprint coercion, RDKit bit-parity claim, symmetric-only specialization, cache identity/resume implementation, API deprecation/compatibility alias, WASM projection, mutable runtime storage exposure, new crate, third-party update, release upload or change to `frag_match` is authorized here. Source-backed bug fixes in the existing owner are permitted only where needed for the supported requested behavior and with required evidence/tests.

## Risks and decisions for oracle

1. **Environment is a real blocking gate, not an implementation failure.** Approval must not imply network permission. Safe next mutation is only persisting the approved plan until inputs are available.
2. **Output transport is the consequential API decision:** approve the canonical synchronous tile-sink/Python ndarray projection with explicit registry representation, or require a concrete alternative before implementation. Do not weaken binding checkers if their signature machinery exposes a real missing representation.
3. **Native MSReady result breadth is large.** Partial wrappers are not completion; all union payloads, mappings, graphs, diagnostics and accounting must survive. Existing detached graph/property wrappers materially reduce scope.
4. **Density folding may produce incompatible widths.** The proposed policy is explicit global pre-write rejection, not chemistry invalidation or fallback; this limitation must be prominent in docs and tested.
5. **Borrow safety depends on exact-version APIs and an explicit caller exclusivity contract.** Tile copies avoid detached output borrows but cannot make concurrent external aliases safe. Do not misrepresent the GIL or memory mapping as synchronization.
6. **Bounded scratch is not bounded total output or OS RSS.** Keep one tile in flight; disclose fingerprint/input storage, destination allocation and file page-cache costs.
7. **Parallel identifier semantics require verification.** Inspect the actual native identifier call path for shared mutable state and stress single/batch equality. Do not add unsafe Send/Sync or silently serialize the entire pipeline to satisfy tests.
8. **Version consistency requires internal dependency bookkeeping.** `__version__` currently derives from workspace Rust. Bump changed local package requirements coherently and prove registry dependencies did not drift; independent package versions need not all become 0.6.1.
9. Full release workspace, existing feature loops and dual artifact builds may expose preexisting environmental or unrelated failures. Record scope and real results; do not fabricate green completion or silently exclude suites.

## Persistence status and environment gate

Oracle decision: **APPROVE**. The subsequent explicit user authorization permits network access; focused artifact validation is still required before behavior implementation.

The parent ran `CARGO_NET_OFFLINE=true cargo check -p cosmolkit-py --locked --offline`; it exited 101 because locked `serde 1.0.229` was not cached. This check was not rerun during plan persistence. Historical status: the offline inputs were missing; subsequent Pixi provisioning and baseline builds are recorded below. The automated focused artifact-test gate is still pending.

## Execution evidence (Pixi bootstrap, in progress)

- Pixi 0.83.0: `pixi install -e dev` succeeded after removing a nonexistent standalone `rustfmt` package; rustfmt is supplied by the resolved Rust package. Python 3.12.16, rustc 1.99.1, rustfmt 1.10.0; NumPy 2.5.4, pytest 9.2.0, RDKit 2026.03.1, gemmi 0.7.5, Sphinx 9.1.1.
- `pixi run -e dev --locked cargo check -p cosmolkit-py --locked` passed; 236 third-party Cargo registry name/version/checksum tuples unchanged. Log: `/tmp/cosmolkit-cargo-baseline.log`.
- Baseline local `pixi publish` succeeded; archive `.pixi/msready-baseline-stage/cosmolkit-0.6.0-ha35fb5c_0.conda`, SHA-256 `390d2fba899c89361780ce5095fd35e5ea0e5e29c690b8cc608766abec380d37`. Installing this exact archive with `pixi add` succeeded in its hash-addressed workspace. It currently contains Python distribution 0.5.0rc15 and runtime 0.5.0-rc.15, as expected before version alignment.
- Baseline release wheel built at `.pixi/msready-wheel-baseline/cosmolkit-0.5.0rc15-cp39-abi3-manylinux_2_28_x86_64.whl`; Pixi PEP 508 local-wheel transport installed and imported it successfully. This smoke workspace is not the final hash-addressed workflow.
- Automated artifact workflow, tests, full API implementation, version alignment and final validation remain unexecuted. Baseline artifacts do not satisfy 0.6.1 acceptance.

### Approved Task 2 / Task 5 dependency ordering correction

Enabling Python's `cap-msready` in Task 2 exposed already registered `Molecule.with_msready` and `Molecule.with_msready_with_params` to the stub checker before their Task 5 projections exist. Immediate `pixi run -e dev --locked test-python python/tests/test_distribution_version.py` exited 1 at stub generation; see `/tmp/msready-version-test.log`. The supervisor approved splitting only that Python dependency feature flag: keep and test 0.6.1 version alignment now, add `cosmolkit/cap-msready` as the final part of the complete Task 5 projection, then immediately run its prescribed stub/build/focused tests. Do not weaken the checker, generate placeholders, or skip validation.

### Continued execution evidence

- Workflow helper unit tests: `pixi run -e dev --locked python -m unittest discover -s dev/tools -p test_python_package_workflow.py -v`, exit 0, 7 passed. The actual feature-matrix run steps are read from CI rather than copied.
- Fresh Conda and wheel artifact tests of `python/tests/test_canonical_morgan_calls.py`: each exit 0, 7 passed; logs `/tmp/msready-morgan-baseline.log`, `/tmp/msready-wheel-morgan-baseline.log`. Initial `test_atom_pair_fingerprint.py` baseline failed 4, passed 1 because its scalar methods remain in unmigrated bindings; retained in `/tmp/msready-test-python-baseline.log`, not suppressed.
- 0.6.1 version alignment: third-party registry tuples unchanged (236); `cargo check -p cosmolkit-py --offline` exit 0. After the approved capability ordering correction, exact fresh Conda artifact distribution/runtime 0.6.1 version regression passed 1/1, log `/tmp/msready-version-test2.log`; artifact SHA256 `2c1fafb37aa6d31bed5cb2b94f9276e64b0d0bcc7a0ca4e00766e946fcd40a0a`. The archive includes generated `cosmolkit/__init__.pyi`. This artifact predates MSReady/bulk and is not final.
- `cargo test -p cosmolkit-batch --release scheduler`: exit 0, 2 unit tests passed. `cargo test -p cosmolkit-batch --release --test ordered_scheduler`: exit 0, 2 integration tests passed. `cargo fmt --all`: exit 0. Logs `/tmp/msready-scheduler-test.log`, `/tmp/msready-ordered-test.log`.

### Owner accessor approval

The supervisor approved narrow immutable accessor additions in `crates/cosmolkit-msready/src/types.rs`: existing public detached fields cannot themselves be used as the compiler-checked callable paths required by binding registry property entries. Preserve native values/ownership, borrowed views where practical and all variant payloads; run owner tests immediately and facade/registry tests. No chemistry, compatibility alias or checker change is authorized by this correction.

### MSReady and artifact-cache progress

- Exact identifier review: `cosmolkit-msready/src/identify.rs::standard_identity` creates fresh local adapter and calls owner `mol_to_inchi`/`inchi_to_inchi_key`; `cosmolkit-inchi/src/lib.rs` allocates separate local `SourceHeap`/engines for each. Focused static-state search found `ichican2.rs` rank-bit atomics initialized by each call's `SetBitCreate` to the same fixed u16 high-bit/complement values and a constant element lookup `OnceLock`; the only `thread_local!` found is test control. The 40-record native test compared every complete result/failure to scalar across default, 1, 2 and 4 workers. No unsafe Send/Sync or whole-pipeline serialization was introduced.
- Native facade `cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict --test msready`: exit 0, 6 passed, log `/tmp/msready-facade-test.log`. Owner value accessor filtered test: exit 0, 1 passed, `/tmp/msready-owner-accessors-test.log`. Feature-selection test ran for cap-msready, cap-msready+cap-batch, full, and no features: each exit 0, 1 passed, `/tmp/msready-feature-matrix-test.log`. Changes after these include enum naming and a products accessor; rerun relevant checks after finalizing.
- Stub generation after complete projection: exit 0, all 1177 enabled registered callables present, syntax parsed. The generator's existing exception duplicate-name check treated `MsReadyFailureKind` as `MsReadyFailure`; exact class-boundary matching and typed borrowed/optional exception fields fixed that false positive without reducing validation. Python `cap-msready` is now enabled as approved Task 5 correction.
- Initial Python build failed on missing non-stubgen `remove_gen_stub` annotations; fixed and reran. A subsequent installed-artifact run exposed Pixi's global Rattler cache collision: new archive SHA `2155704fa724c0f96bca6b5abcdcf2e9af689afcbcde9e69a9b7773fd20e8156` had extension SHA `7c73dd4edcee1aecb30f7ed05bcb9dcfb0c67c4a5977d07ee27225bb8b7297f7`, but the global cache supplied previous archive's extension SHA `fdfcf603f190468d00959d381539dfe4ab06208a0cfb4405823cd64d83051704`. Isolated `RATTLER_CACHE_DIR` verified correct bytes; workflow now isolates cache by artifact hash and compares installed native binary against archive bytes before any tests. Helper tests exit 0, 8 passed (`/tmp/msready-cache-helper-test.log`).
- With isolated cache and native SHA guard, `test-python python/tests/test_msready.py` passed 6/6 (`/tmp/msready-python-test3.log`); expanded hydrogen/disposition coverage immediately reran as `/tmp/msready-python-test4.log` and is currently in progress. These are interim artifacts, not final release acceptance.
- Bounded owner `tanimoto_row` delegates to scalar, checks destination and widths before writes, uses NaN for missing and f64-to-f32 conversion; focused and full owner release tests are running, `/tmp/msready-tanimoto-row-test.log` and `/tmp/msready-fingerprints-suite.log`.

- Final expanded exact-artifact Python MSReady focused run: 7 passed, 0 failed (`/tmp/msready-python-test4.log`); installed native hash checked. Afterward, its batch input stub was corrected to `Sequence[str]` to match the public contract and the same focused task rerun (`/tmp/msready-python-test5.log`, in progress).
- `cargo test -p cosmolkit-fingerprints --release tanimoto_row_tests`: exit 0, 2 passed. Full `cargo test -p cosmolkit-fingerprints --release`: exit 0, 336 passed, 0 failed/ignored across six suites; `/tmp/msready-fingerprints-suite.log`. `cargo fmt --all`: exit 0.
- Task 7 FeaturePatterns structural metadata encoding is awaiting a narrow supervisor/oracle decision; public `QueryGraph` is not serde-serializable, fallible SMARTS serialization is gated by `cap-search`, which minimal bulk must not enable. Continue independent typed preparation/error paths without freezing a metadata encoding.
- Task 7 independent work while structural metadata decision is pending: canonical typed config/family/controls, global owner validation, bounded chunked preparation, typed source-preserving parse/Morgan/topological/missing errors, row masks, origin and actual-width metadata are implemented and registered. Rust `cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict --test bulk_similarity` exit 0, 6 passed (`/tmp/msready-bulk-prep-test5.log`): nondefault Morgan generator/call arrays, parser settings, feature-pattern forwarding, topological scalar/folding, provenance, parse/generator causes and invalid global parameters. Python now has canonical `MorganInvariants.feature_patterns` constructor; focused Python validation is part of Task 9 after bulk projections exist. JSON metadata graph encoding and the rest of Task 7 are not complete; do not mark Task 7 complete.
- Latest Python MSReady focused artifact rerun after Sequence signature fix: exit 0, 7 passed (`/tmp/msready-python-test5.log`).

### Approved QueryGraph descriptor dependency

Oracle report `a83eb671-ad4e-48e8-b68b-ccada2fb47d9/querygraph-metadata-decision.md` approved and supervisor authorized a one-way versioned, exact stored-state query parameter descriptor in `cosmolkit-search`; a thin forwarding entrypoint in the already dependent `cosmolkit-fingerprints`; and narrowly missing immutable getters in `cosmolkit-model/src/query.rs`. No model serializer, decoder, new dependency/crate, `cap-search`, SMARTS conversion, clone semantics change or chemical normalization is authorized. Encode all predicate variants, ordered nested structures, bytes, exact float bits, optional collections, metadata/groups/ring state and ordered property records. Capture descriptors from borrowed original patterns before any config clone, and retain immutable descriptors on batch cloning/retrieval. Run the report's exhaustive focused owner tests and minimal-feature facade tests immediately.

### Pending MSReady review regression

Early review report `278a6fad-e58d-41e6-8136-cad7d9f6e0c3/msready-early-review.md` found no concrete projection/threading defect but identified insufficient snapshot coverage: existing Python tests compare only topology counts and omit original properties, writer params and complete nested failure evidence. Supervisor approved deferring the **test edit itself** until Task 9 has completed bulk projections because already-registered Task 7 bulk callables are intentionally absent from Python until that task and the mandatory stubs-first checker would otherwise reject an immediate artifact test. At that point extend scalar/batch full topology/property/writer/failure snapshots, include `O.CN(=O)(=O)C` at a distinct batch index and verify native component/atom indices survive; immediately run the strengthened MSReady and bulk tests against fresh verified artifacts. Do not gate registry entries or weaken/bypass the checker. MSReady acceptance coverage remains open until then.

### Facade JSON dependency correction

The descriptor oracle assumed the facade could directly name transitive `serde_json`, but `crates/cosmolkit/Cargo.toml` declared it only as a dev dependency; the minimal bulk Cargo check failed with unresolved `serde_json` (`/tmp/msready-bulk-metadata-check.log`). The supervisor narrowly approved an optional production `serde_json` edge activated by `cap-fingerprints`, keeping its existing dev declaration and the exact locked registry tuple. Do not reexport a third-party crate through fingerprints merely to avoid the explicit edge. The search encoder and fingerprints forwarding ownership remain unchanged; no crate, capability, bundle-membership or third-party version change is authorized.

### Dependency-aware Task 8 scheduling

Supervisor approved implementing the independent native Task 8 tile coordinator against stored immutable descriptors while Task 7 remains open for the Python FeaturePatterns exact-state transport decision. Run its immediate Rust tests; do not mark Task 7 or Task 9 complete before resolving that transport. Descriptor owner tests: model accessor 1/1 (`/tmp/msready-model-accessor-test.log`); search minimal-feature structural tests 5/5 (`/tmp/msready-descriptor-test3.log`); fingerprint forwarding test 1/1 (`/tmp/msready-morgan-descriptor-test.log`); minimal facade metadata tests 6/6 (`/tmp/msready-bulk-metadata-minimal-test.log`). Rust batch metadata captures borrowed query descriptors before any clone, and repeated access/batch clone stability is tested.

### Approved output transport declaration

Oracle report `aa1c8a68-d6ef-4292-a2e2-8ffc28073dc0/bulk-output-transport-decision.md` and supervisor authorize a narrow typed optional `python_output_transport` within the existing callable contract and generator. It describes only a native-endian C-contiguous 2D float32 ndarray sink projection (`output` Rust callback, optional Python `out`, `BulkSimilarityResult.scores`). The actual Rust signature, summary and error remain compiler-checked and truthful. Validate module/value-returning/operation-free shape, actual mutable FnMut tile/error, registered tile accessors and rejects. Run focused parser and real compile-pass/fail fixtures immediately, full macro tests, default/minimal facade schema, strict facade checks/tests and fmt. No `python_adapters` misuse, fake arguments, unchecked bypass, second registry, raw pointers, Send or static lifetime requirements.

### Approved exact QueryGraph snapshot

Oracle `505a659e-2f80-48ed-bff1-c55af6930828/querygraph-python-preservation-decision.md` and supervisor approved `QueryGraph::copy_stored_state` in the model, with private exhaustive recursive state-copy helpers. Preserve every field and leave source-defined Clone/source_copy unchanged. Implement manual Clone only for Native facade `MorganInvariants` using this snapshot; update the first Python feature-pattern handoff to snapshot rather than source-clone. Cover all constructor/getter/config/detached ownership boundaries and retain borrowed-original metadata capture. Required immediate model, facade, private Python seam and built-extension tests remain mandatory; no decoder, public test bridge, Arc redesign or change to source copying is authorized.

### Snapshot and Python transport execution

- Exact snapshot model and facade unit tests passed; private embedded-Python constructor/getter/reconstruction seam passed 1/1 (`/tmp/msready-python-snapshot-test.log`), search descriptor test passed 6/6 (`/tmp/msready-descriptor-test4.log`). Ordinary source clone remains distinct. Built-extension recursive pattern regression is in the fresh artifact test currently running; do not mark acceptance before it passes.
- Typed output declaration parser and real rustc fixtures passed, full macro suite passed 121 tests with one ignored, and focused default/minimal schema tests passed 1/1 each (`/tmp/msready-transport-schema-default2.log`, `/tmp/msready-transport-schema-minimal2.log`). Native facade coordinator integration tests passed 8/8 (`/tmp/msready-coordinator-facade-test.log`); its convenience path uses one executor for both axes and scoring.
- Python bulk projections, safe attached NumPy tile copies and regenerated stubs compile (`/tmp/msready-python-bulk-check.log` and `/tmp/msready-bulk-stubgen.log`, 1185 enabled callables); a fresh verified Conda artifact test covering scalar parity, feature-pattern handoffs, errors, rectangular tiling and output validation is running (`/tmp/msready-python-bulk-test1.log`). The strengthened complete MSReady scalar/batch regression including partial valence failure at index 3 is running separately (`/tmp/msready-python-msready-review-test.log`). Neither is yet a pass. Final review and full validation remain open.
- Mandatory `pixi run -e dev --locked cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict` exited 101, not a pass: 3 `conformer_original_fixed19` tests could not read missing `testdata/conformer/expected/rdkit/smiles_small/conformer_generation.jsonl`; test source requires SHA-256 `710255e3ace6d263cbbe47e7e68dd71db2cb5ca8986456c78c042bbd9dc6c352` and forbids regenerating expectations to fit implementation. This is the same pre-existing missing fixture documented in `dev/plans/msready_pipeline_plan.md`. Supervisor directed no regeneration, rebaseline, exclusion or weakening; continue all remaining unexcluded gates, and use exact trusted archived bytes only if an already-documented pinned source is found and its complete SHA verifies. Log `/tmp/msready-strict-facade-suite.log`.
- Verified fresh interim Conda artifact `ab8e942e836b31a81cc83313feaf7ec4aafd7944444d56309df9c8e2b36d1a46`, native SHA `877423f13e0b11610a57e84c15934144c02e595083bd420b579d670ae0ca68c1`, passed Python bulk focused tests 9/9 (`/tmp/msready-bulk-conda-direct-test.log`), including recursive feature-pattern constructor/getter/reconstruction/detached-reuse. This artifact predates the final source and is not a release artifact.
- Review P2 artifact-environment reuse fix: effective test-tool manifest SHA-256 is part of workspace path and receipt; receipt mismatch is rejected. Regression holds artifact bytes constant while changing pytest constraints and verifies a fresh install workspace, stable same-manifest reuse and tamper rejection. Immediate `pixi run -e dev --locked python -m unittest discover -s dev/tools -p test_python_package_workflow.py -v` passed 9/9 (`/tmp/msready-workflow-manifest-tests.log`). Final artifacts must be tested with this updated workflow; earlier tasks launched before this edit are interim evidence only.
- Exact recursive stored-state built-extension regression additionally asserts nested carbon/oxygen atoms and original `_SmilesStart` property bytes/value survive construction, getter, reconstruction, detached ownership and reuse: 1/1 passed (`/tmp/msready-feature-pattern-extension-test.log`). Focused output regressions (empty/all-invalid, zero-popcount, one-cell tiles, aligned contiguous view, non-C/F rejection, positive controls, resumable 128x96 memmap flush/reopen) passed 2/2; folded heterogeneous widths and empty opposite axis passed 1/1. Strengthened MSReady regression passed 7/7 on fresh hash-verified Conda (`/tmp/msready-python-msready-review-test.log`).
- Full Sphinx strict smoke (`python -m sphinx -W --keep-going -E -b html`, verified interim artifact) exited 1 on 125 pre-existing missing `:members:` autodoc exports in existing API docs; new page's one title warning was corrected and rerun, and no remaining warning names `msready_bulk.rst` (`/tmp/msready-docs-smoke2.log`). No checker suppression or unrelated API changes. Focused basedpyright after test fixes reported 0 errors/374 warnings and exited 1 (`/tmp/msready-typecheck-focused2.log`); unexcluded full `basedpyright python/tests python/examples` exited 1 with 884 errors/4998 warnings (`/tmp/msready-typecheck-full.log`) across existing suites. Neither is a pass; final current-artifact checks still required.
- Independent bulk review P1/P2: factored source dense-count bound validation into fingerprint owner and call it from bulk preflight without changing reusable constructor; wrap late native errors with completion count and typed original source, preserving Python error kind/cause. Private deterministic allocation, Python borrow-conflict/original interruption and rich nested stored-state seam regressions plus Python sentinel regression were added; immediate test commands are queued behind the unexcluded workspace Cargo lock. The new Python preflight regression intentionally failed against earlier pre-fix Conda `4822...` (21 passed/1 failed, `/tmp/msready-current-workflow-conda-test.log`), reproducing review P1; it is not evidence about the changed source. Fresh post-fix artifact is required.
- Unexcluded `cargo test --workspace --release --features cosmolkit/op-contracts-strict,cosmolkit/cap-msready` exited 101 at the same 3 missing conformer fixed19 references (`/tmp/msready-workspace-release.log`). Because the source review fixes landed during this long build, this is explicitly mixed-state gate inventory, not final-state acceptance; rerun the exact unexcluded gate on the final stable tree.
- Review P1 fix focused native release test passed 1/1 (`/tmp/msready-dense-preflight-test.log`), preserving reusable generator constructor and rejecting empty/nonempty/precomputed requests before sink. Deterministic native late-allocation debug regression passed 1/1 (`/tmp/msready-late-allocation-debug.log`); embedded Python debug transport tests passed 2/2 (`/tmp/msready-output-interrupt-debug2.log`), including real first-tile commit followed by original KeyboardInterrupt identity/context and an active rust-numpy borrow conflict. Expanded rich recursive Python seam passed 1/1 (`/tmp/msready-python-rich-snapshot-debug2.log`) with bytes, conformer, stereo/substance groups and ring state. The initial embedded commands omitted required `--no-default-features` and failed linking against extension-mode Python; corrected commands passed and release variants are queued. Rust fmt passed. Final artifact tests and full post-fix owner/workspace gates remain open.
- Supervisor approved narrow StringVector projection closure. Added canonical checked owner string-vector and raw-byte-vector registry callables; text decoding is strict and byte accessor preserves invalid UTF-8. Embedded Python regression passed 1/1, checking valid strings, raw NUL/non-UTF8 bytes, strict decode failure and wrong-kind propagation (`/tmp/msready-property-vector-test2.log`); generated stubs contain both methods and 1187 enabled callables (`/tmp/msready-property-stubgen.log`). Initial attempt to register one Rust getter twice was rejected by the existing macro (no checker bypass); fixed via a narrow owner bytes accessor delegating to the original value getter. Built-extension accessor test is queued.
- The unexcluded dev-test gate exited 101 (9750 passed / 38 failed / 82 ignored, 340 targets; `/tmp/msready-dev-workspace-final.log`), including stale in-scope feature/registry expectations and unrelated missing conformer, forcefield, depiction, RDKit fixtures and WASM path permission. Exact fixture inventory updated to include approved `dep:serde_json`, literal ordered Native MSReady/bulk IDs and actual registration roles/statuses, preserving the existing full-inventory/uniqueness checks; immediate feature-selection test passed 1/1 and full schema passed 13/13 (`/tmp/msready-feature-selection-postreview-test.log`, `/tmp/msready-schema-postreview-test2.log`). Minimal schema variants are queued. The dev-test gate ran before these fixes and is not final-state evidence.
- Frozen `MsReadyFailureEvidence` registry role discrepancy: initial schema mismatch was mistakenly matched to live `Result`; the pre-existing exact test expected `Error`, and no approved role change was found. Supervisor directed restoring the original Error contract. Registry role and original explicit assertion were restored, and the full affected schema passed 13/13 immediately (`/tmp/msready-schema-frozen-role-test.log`); no test was weakened.
- Restoring the original Error role exposed an existing stub-generator assumption that every error-role value with registered properties must be a Python exception. Updated the generic path to accept a pre-generated value class only when every registered property exists, while retaining duplicate-class rejection; absent properties and duplicate/inherited exception classes are explicitly rejected. Immediate guard unit test passed 1/1 (`/tmp/msready-stub-guard-test.log`); generator rerun is queued. Initial generation correctly failed rather than replacing the stub (`/tmp/msready-frozen-role-stubgen.log`).
- Repeat dev-test inventory after in-scope schema/feature fixes: exit 101, 9754 passed / 34 failed / 82 ignored across 340 targets; the feature-selection and schema suites now pass, leaving 9 out-of-scope targets with absent conformer/forcefield/depiction/RDKit fixtures or WASM path permission (`/tmp/msready-dev-workspace-complete-final.log`). Final post-role rerun remains queued. The 17-leaf/composed feature check loop passed; release-tool tests 11/11 and CI-coverage tests 8/8 passed. Fmt check passed.
- Hash/manifest-verified interim wheel `8b91f46a8454a16977ff8961559b5060450c215294398a36f47ccebf7fab69be` reports 0.6.1, native SHA `20b93aba1eb6d04656b6db7b1360e7d9578261e442f7f71f8b6e5ff63e6161ab`, and passed all 23 focused MSReady/bulk/version tests (`/tmp/msready-wheel-postreview-final.log`). It predates the frozen-role/stub-guard correction; final post-role archives remain required.
- Post-role unexcluded dev-test repeat also exited 101, again 9754 passed / 34 failed / 82 ignored across 340 targets, the same 9 external fixture/permission targets (`/tmp/msready-dev-workspace-verified-final.log`); no in-scope schema/feature failures. Corrected embedded rich query state release test passed 1/1 (`/tmp/msready-python-rich-snapshot-test2.log`); fresh Conda dense-preflight sentinel test passed 1/1 under the manifest-hashed workflow (`/tmp/msready-dense-python-test.log`). Final complete dual artifacts remain queued.

- Post-review full Native bulk facade integration passed 10/10 (`/tmp/msready-bulk-facade-postreview.log`), including global dense preflight and existing complete forwarding/folding/metadata/tiled sink tests; owner full release suite and private allocation test also passed.
- Re-ran output-transport parser and real compiler fixtures after corrections: the first overly specific `python_output_transport` filter selected 0 tests and is not a pass; corrected `output_transport` selected and passed 2/2 (`/tmp/msready-macro-transport-final2.log`). Post-role minimal MSReady schema passed 6/6 (`/tmp/msready-schema-msready-frozen-role.log`).
- Manifest-keyed Conda `f710f595d0abf9121af49479221a670b8cd7a55e251cebe785a4e3612e9627c0` and wheel `188cf1bafc0de5872b3eb92377844ff2f23b5ecd83b08b43e1f9a60283b77152` each passed 23/23 MSReady/bulk/version tests with native binary guards. Conda exact workspace/receipt reuse was checked twice and both examples executed, including reopened memmap (`/tmp/msready-conda-reuse-examples.log`). These tasks started before the final frozen-role/stub-guard change and are retained as interim evidence; final post-role builds are separately queued.
- Against this verified Conda archive, full unexcluded Python suite exited 2 during collection because the original fixed19 reference is missing (`/tmp/msready-conda-unexcluded-python.log`); Sphinx strict exited 1 with 125 existing missing-export warnings and none on the new page (`/tmp/msready-docs-artifact-final.log`); full basedpyright exited 1 with 884 errors/5001 warnings (`/tmp/msready-typecheck-artifact-final.log`). No checker weakening or suite exclusions were used.
- Final stable unexcluded release workspace gate exited 101 at the same three absent fixed19 golden cases (`/tmp/msready-workspace-verified-final.log`); no fixture generation, exclusion or expectation change. This is not a workspace pass.
- Final post-role/stub-guard wheel `d532d63438f51e6ea7aed8675f2ea04c7da717c9c4712624cbbdc95672e9e3f4` passed all 23 focused MSReady/bulk/version tests under manifest-hashed verified Pixi environment (`/tmp/msready-wheel-verified-final.log`); runtime 0.6.1, native extension SHA `4d2aa0eb417ceaf1f5b97b03a9230aac66dc91d61f38fcd6558e9d6e12f17ad7`, Python 3.12.16, NumPy 2.5.4. Wheel METADATA: Name cosmolkit, Version 0.6.1, Requires-Python >=3.9, numpy>=1.23. Repeat receipt/install verification, examples and unexcluded full Python suite are running.
- Final post-role `cargo test -p cosmolkit --release --features cap-msready,op-contracts-strict` exited 101 at the same 3 missing fixed19 fixtures (`/tmp/msready-strict-facade-verified-final.log`), not a pass; focused MSReady facade passed 6/6 (`/tmp/msready-msready-facade-final.log`). Final wheel receipt was successfully reused twice and both examples passed (`/tmp/msready-wheel-reuse-examples-final.log`); unexcluded wheel Python suite exited 2 on the same missing fixed19 fixture at collection (`/tmp/msready-wheel-python-suite-final.log`).

- Final post-role manifest-keyed Conda `3ef5f4eff6b8c5029de113ba403a7f87f024857a799ba2b26d60f53afe8fc097` passed 23/23 focused MSReady/bulk/version tests (`/tmp/msready-conda-verified-final.log`), runtime 0.6.1, native extension SHA `a1294d166a3bee6597402f820b08da93bb4ebe0c24f652e07957ece53f316c3f`, Python 3.12.16 and NumPy 2.5.4. Conda `info/index.json` declares 0.6.1, python >=3.12, numpy >=1.23 and linux-64; exact archive receipt/import reuse twice and both examples passed (`/tmp/msready-conda-reuse-examples-verified.log`). Final wheel `d532d63438f51e6ea7aed8675f2ea04c7da717c9c4712624cbbdc95672e9e3f4` similarly passed 23/23, duplicate receipt/import checks and both examples; wheel METADATA declares 0.6.1, Python >=3.9 and numpy >=1.23. No upload performed.
- Final Conda unexcluded Python suite exited 2 on missing pinned fixed19 reference during collection (`/tmp/msready-conda-python-suite-verified.log`); final wheel same (`/tmp/msready-wheel-python-suite-final.log`). Final artifact Sphinx -W exited 1 on 125 unrelated missing-export warnings (`/tmp/msready-docs-verified.log`); final full basedpyright exited 1 with 884 errors/5001 warnings (`/tmp/msready-typecheck-verified.log`). Stable strict facade and unexcluded workspace each exited 101 after 443 passed/3 missing fixed19 failures/0 ignored. These are real outstanding validation blockers, not passes. Final `cargo fmt --all --check` and `cargo check -p cosmolkit --features cap-msready,op-contracts-strict` passed.
- Final CI minimal facade gate `cargo test -p cosmolkit --no-default-features --profile dev-test --features op-contracts-strict` passed (`/tmp/msready-minimal-facade-verified.log`), and core-bundle feature-selection gate passed 7/7 (`/tmp/msready-core-feature-verified.log`). All 17 CI leaf/composed feature checks and minimal/default checks passed. Final fmt check passed.

### Final Python reference and group-snapshot review follow-up

- Expanded `python/docs/source/msready_bulk.rst` with actual generated signatures, Native parameter defaults, result/error/mask semantics, fingerprint settings, zero-popcount behavior, threading/determinism, feature opt-in and numeric tile scratch/storage bounds. After the final wording edit, Sphinx strict against the verified installed Conda artifact exited 1 with the same 125 existing missing-export warnings and no warning on the new page (`/tmp/msready-retry-sphinx.log`); not a documentation gate pass.
- Corrected `python/tests/test_msready.py` to access `SubstanceGroupKind.generic_value` as a property and identify each typed group kind. Added a builder-based unsupported-group failure regression checking retained Data and Superatom kinds in the original topology. Immediate rebuilt verified Conda targeted test passed 1/1 (`/tmp/msready-group-revival-conda.log`). Final rebuilt verified Conda and wheel suites each passed 24/24: 9 MSReady, 14 bulk, 1 distribution version (`/tmp/msready-revival-conda-all.log`, `/tmp/msready-revival-wheel-all.log`); these supersede the earlier 23-test focused counts.
- Conda archive SHA256 `1933430e3a1e26ac55123f5e39f90bfaaea413ad55297f23666408ea871ed033`, installed extension SHA256 `a1294d166a3bee6597402f820b08da93bb4ebe0c24f652e07957ece53f316c3f`; wheel SHA256 `30fbab93900e9e775a36f8c18c89746ebf925f1d520ced86338b5e51caba962a`, installed extension SHA256 `4d2aa0eb417ceaf1f5b97b03a9230aac66dc91d61f38fcd6558e9d6e12f17ad7`. Both identify runtime/distribution 0.6.1 in isolated hash-verified environments, Python 3.12.16 and NumPy 2.5.4. Neither this follow-up nor its artifacts resolve the documented broader fixture, full Sphinx or typecheck blockers.
