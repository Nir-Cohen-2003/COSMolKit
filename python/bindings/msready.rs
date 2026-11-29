//! Complete readonly projection of Native MSReady values.
use crate::chemical_params::SmilesWriteParams;
use crate::chemical_values::enum_value;
use crate::mapping_values::TopologyMapping;
use crate::metadata_values::MoleculeProperties;
use crate::topology_values::TopologyBlock;
use ::cosmolkit as ck;
use pyo3::{BoundObject, type_hint_union};
use pyo3::{prelude::*, types::PyBytes};

enum_value!(MsReadyStage, {
    Input,
    Validation,
    Disconnection,
    Exclusion,
    Normalization,
    Finalization,
    Identifier,
    Accounting,
});

enum_value!(MsReadyFailureKind, {
    InvalidInput,
    InvalidValence,
    UnsupportedChemistry,
    UnsupportedIdentifier,
    InvariantViolation,
    OwnerError,
    TransformationLimit,
    TransformationCycle,
});

enum_value!(MsReadyEventKind, {
    ParserRadicalInitialization,
    AlkaliDisconnection,
    GroupRewrite,
    InternalProtonTransfer,
    ReservoirDeprotonation,
    ReservoirProtonation,
    LabelledReservoirBlocked,
});

enum_value!(MsReadyStatusTag, {
    Products,
    NoEligibleComponent,
});

enum_value!(MsReadyProtonCarrierTag, {
    InferredOrdinary,
    BracketOrdinary,
    ExplicitAtom,
    TrackedIsotope,
    Reservoir,
    NoCarrier,
});

enum_value!(MsReadyHydrogenDispositionTag, {
    FoldedInto,
    Retained,
    RetainedIsotope,
    DeletedToReservoir,
});

enum_value!(MsReadyAtomDispositionTag, {
    Retained,
    FoldedHydrogen,
    DeletedToReservoir,
    Excluded,
});

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Input component and atom or bond locations associated with evidence.
pub struct MsReadyLocation {
    pub(crate) inner: ck::MsReadyLocation,
}
}
#[pymethods]
impl MsReadyLocation {
    #[getter]
    /// Index of the original input component.
    fn input_component(&self) -> Option<usize> {
        self.inner.input_component
    }
    #[getter]
    /// Index of the relevant component.
    fn component_index(&self) -> Option<usize> {
        self.inner.component_index
    }
    #[getter]
    /// Identifier of the applicable transformation rule.
    fn rule_id(&self) -> Option<String> {
        self.inner.rule_id.clone()
    }
    #[getter]
    /// Input atom indices associated with this record.
    fn atom_indices(&self) -> Vec<usize> {
        self.inner.atom_indices.clone()
    }
    #[getter]
    /// Input bond indices associated with this record.
    fn bond_indices(&self) -> Vec<usize> {
        self.inner.bond_indices.clone()
    }
    #[getter]
    /// Native owner category associated with this evidence, if present.
    fn owner_category(&self) -> Option<String> {
        self.inner.owner_category.clone()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Caller record metadata and the actual parsed SMILES.
pub struct MsReadyInputLink {
    pub(crate) inner: ck::MsReadyInputLink,
}
}
#[pymethods]
impl MsReadyInputLink {
    #[getter]
    /// Caller-provided record identifier, if present.
    fn record_id(&self) -> Option<String> {
        self.inner.record_id.clone()
    }
    #[getter]
    /// Caller-provided archival SMILES, if present.
    fn original_smiles(&self) -> Option<String> {
        self.inner.original_smiles.clone()
    }
    #[getter]
    /// SMILES text actually parsed, if present.
    fn source_smiles(&self) -> Option<String> {
        self.inner.source_smiles.clone()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Input link and accumulated diagnostics retained on failure.
pub struct MsReadyFailureEvidence {
    pub(crate) inner: ck::MsReadyFailureEvidence,
}
}
#[pymethods]
impl MsReadyFailureEvidence {
    #[getter]
    /// Caller metadata and actual parsed input text.
    fn input_link(&self) -> MsReadyInputLink {
        MsReadyInputLink {
            inner: self.inner.input_link.clone(),
        }
    }
    #[getter]
    /// Input-indexed location associated with the evidence.
    fn location(&self) -> MsReadyLocation {
        MsReadyLocation {
            inner: self.inner.location.clone(),
        }
    }
    #[getter]
    /// Excluded components and their source evidence.
    fn exclusions(&self) -> Vec<MsReadyExclusion> {
        self.inner
            .exclusions
            .iter()
            .cloned()
            .map(|inner| MsReadyExclusion { inner })
            .collect()
    }
    #[getter]
    /// Recorded transformations in execution order.
    fn events(&self) -> Vec<MsReadyEvent> {
        self.inner
            .events
            .iter()
            .cloned()
            .map(|inner| MsReadyEvent { inner })
            .collect()
    }
    #[getter]
    /// Warnings retained by the run.
    fn warnings(&self) -> Vec<MsReadyWarning> {
        self.inner
            .warnings
            .iter()
            .cloned()
            .map(|inner| MsReadyWarning { inner })
            .collect()
    }
}

ck::project_configuration!(ck::MsReadyParams);

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Detached topology and properties of the original input.
pub struct MsReadyOriginal {
    pub(crate) inner: ck::MsReadyOriginal,
}
}
#[pymethods]
impl MsReadyOriginal {
    #[getter]
    /// Detached topology snapshot.
    fn topology(&self) -> TopologyBlock {
        TopologyBlock::from_detached(self.inner.topology.clone())
    }
    #[getter]
    /// Detached molecular property snapshot.
    fn properties(&self) -> MoleculeProperties {
        MoleculeProperties {
            inner: self.inner.properties.clone(),
        }
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Profile identity, source hashes and identifier settings for a run.
pub struct MsReadyRunInfo {
    pub(crate) inner: ck::MsReadyRunInfo,
}
}
#[pymethods]
impl MsReadyRunInfo {
    #[getter]
    /// Identifier of the MSReady profile.
    fn profile_id(&self) -> &'static str {
        self.inner.profile_id
    }
    #[getter]
    /// Version of the MSReady profile.
    fn profile_version(&self) -> &'static str {
        self.inner.profile_version
    }
    #[getter]
    /// Behavior description of the selected profile.
    fn behavior(&self) -> &'static str {
        self.inner.behavior
    }
    #[getter]
    /// SHA-256 of the profile transformation rules.
    fn rule_sha256(&self) -> &'static str {
        self.inner.rule_sha256
    }
    #[getter]
    /// SHA-256 of the exclusion source.
    fn exclusion_sha256(&self) -> &'static str {
        self.inner.exclusion_sha256
    }
    #[getter]
    /// SHA-256 of the exclusion variants.
    fn exclusion_variants_sha256(&self) -> &'static str {
        self.inner.exclusion_variants_sha256
    }
    #[getter]
    /// SHA-256 of the nitrate templates.
    fn nitrate_templates_sha256(&self) -> &'static str {
        self.inner.nitrate_templates_sha256
    }
    #[getter]
    /// Version of the identifier engine used by the profile.
    fn inchi_engine_version(&self) -> &'static str {
        self.inner.inchi_engine_version
    }
    #[getter]
    /// SMILES writer settings used by this run.
    fn writer_params(&self, py: Python<'_>) -> PyResult<SmilesWriteParams> {
        SmilesWriteParams::from_rust(py, self.inner.writer_params.clone())
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Detached MSReady outcome with products and diagnostic evidence.
pub struct MsReadyResult {
    pub(crate) inner: ck::MsReadyResult,
}
}
#[pymethods]
impl MsReadyResult {
    #[getter]
    /// Original input snapshot, when available.
    fn original(&self) -> MsReadyOriginal {
        MsReadyOriginal {
            inner: self.inner.original.clone(),
        }
    }
    #[getter]
    /// Caller metadata and actual parsed input text.
    fn input_link(&self) -> MsReadyInputLink {
        MsReadyInputLink {
            inner: self.inner.input_link.clone(),
        }
    }
    #[getter]
    /// Profile and source information for the run.
    fn run_info(&self) -> MsReadyRunInfo {
        MsReadyRunInfo {
            inner: self.inner.run_info.clone(),
        }
    }
    #[getter]
    /// Successful outcome variant.
    fn status(&self) -> MsReadyStatus {
        MsReadyStatus {
            inner: self.inner.status.clone(),
        }
    }
    #[getter]
    /// Excluded components and their source evidence.
    fn exclusions(&self) -> Vec<MsReadyExclusion> {
        self.inner
            .exclusions
            .iter()
            .cloned()
            .map(|inner| MsReadyExclusion { inner })
            .collect()
    }
    #[getter]
    /// Recorded transformations in execution order.
    fn events(&self) -> Vec<MsReadyEvent> {
        self.inner
            .events
            .iter()
            .cloned()
            .map(|inner| MsReadyEvent { inner })
            .collect()
    }
    #[getter]
    /// Warnings retained by the run.
    fn warnings(&self) -> Vec<MsReadyWarning> {
        self.inner
            .warnings
            .iter()
            .cloned()
            .map(|inner| MsReadyWarning { inner })
            .collect()
    }
    #[getter]
    /// Outcome of each input atom.
    fn atom_dispositions(&self) -> Vec<MsReadyAtomDisposition> {
        self.inner
            .atom_dispositions
            .iter()
            .cloned()
            .map(|inner| MsReadyAtomDisposition { inner })
            .collect()
    }
    #[getter]
    /// Deduplicated products in result order.
    fn products(&self) -> Vec<MsReadyProduct> {
        self.inner
            .products()
            .iter()
            .cloned()
            .map(|inner| MsReadyProduct { inner })
            .collect()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// A deduplicated product with identifiers, composition and origins.
pub struct MsReadyProduct {
    pub(crate) inner: ck::MsReadyProduct,
}
}
#[pymethods]
impl MsReadyProduct {
    #[getter]
    /// Detached topology snapshot.
    fn topology(&self) -> TopologyBlock {
        TopologyBlock::from_detached(self.inner.topology.clone())
    }
    #[getter]
    /// Canonical SMILES for the product.
    fn canonical_smiles(&self) -> String {
        self.inner.canonical_smiles.clone()
    }
    #[getter]
    /// InChI identifier for the product.
    fn inchi(&self) -> String {
        self.inner.inchi.clone()
    }
    #[getter]
    /// InChIKey identifier for the product.
    fn inchi_key(&self) -> String {
        self.inner.inchi_key.clone()
    }
    #[getter]
    /// Identifier engine status and diagnostics.
    fn identifier(&self) -> MsReadyIdentifierDiagnostics {
        MsReadyIdentifierDiagnostics {
            inner: self.inner.identifier.clone(),
        }
    }
    #[getter]
    /// Molecular formula of the product.
    fn formula(&self) -> String {
        self.inner.formula.clone()
    }
    #[getter]
    /// Element and isotope counts of the product.
    fn isotope_composition(&self) -> Vec<MsReadyCompositionEntry> {
        self.inner
            .isotope_composition
            .iter()
            .cloned()
            .map(|inner| MsReadyCompositionEntry { inner })
            .collect()
    }
    #[getter]
    /// Total formal charge of the product.
    fn formal_charge(&self) -> i32 {
        self.inner.formal_charge
    }
    #[getter]
    /// Sum of neutral atomic masses for the product.
    fn neutral_atom_mass(&self) -> f64 {
        self.inner.neutral_atom_mass
    }
    #[getter]
    /// Input components contributing to this product.
    fn origins(&self) -> Vec<MsReadyOrigin> {
        self.inner
            .origins
            .iter()
            .cloned()
            .map(|inner| MsReadyOrigin { inner })
            .collect()
    }
    #[getter]
    /// Number of contributing product origins.
    fn multiplicity(&self) -> usize {
        self.inner.multiplicity
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Identifier engine result, messages and diagnostic log.
pub struct MsReadyIdentifierDiagnostics {
    pub(crate) inner: ck::MsReadyIdentifierDiagnostics,
}
}
#[pymethods]
impl MsReadyIdentifierDiagnostics {
    #[getter]
    /// Version of the identifier engine.
    fn engine_version(&self) -> &'static str {
        self.inner.engine_version
    }
    #[getter]
    /// Native identifier engine return code.
    fn return_code(&self) -> i32 {
        self.inner.return_code
    }
    #[getter]
    /// Original message bytes from the identifier engine.
    fn message<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.message)
    }
    #[getter]
    /// Original log bytes from the identifier engine.
    fn log<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.log)
    }
    #[getter]
    /// Identifier diagnostics in their original order.
    fn diagnostics(&self) -> Vec<String> {
        self.inner.diagnostics.clone()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Count of an element and optional isotope in a product.
pub struct MsReadyCompositionEntry {
    pub(crate) inner: ck::MsReadyCompositionEntry,
}
}
#[pymethods]
impl MsReadyCompositionEntry {
    #[getter]
    /// Atomic number of this composition entry.
    fn atomic_number(&self) -> u8 {
        self.inner.atomic_number
    }
    #[getter]
    /// Isotope mass number, when present.
    fn isotope(&self) -> Option<u16> {
        self.inner.isotope
    }
    #[getter]
    /// Number of atoms in this composition entry.
    fn count(&self) -> u32 {
        self.inner.count
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Input component and topology mapping contributing to a product.
pub struct MsReadyOrigin {
    pub(crate) inner: ck::MsReadyOrigin,
}
}
#[pymethods]
impl MsReadyOrigin {
    #[getter]
    /// Index of the original input component.
    fn input_component(&self) -> usize {
        self.inner.input_component
    }
    #[getter]
    /// Index of the relevant component.
    fn component_index(&self) -> usize {
        self.inner.component_index
    }
    #[getter]
    /// Index of the final component before deduplication.
    fn final_component_index(&self) -> usize {
        self.inner.final_component_index
    }
    #[getter]
    /// Input atom indices associated with this record.
    fn atom_indices(&self) -> Vec<usize> {
        self.inner.atom_indices.clone()
    }
    #[getter]
    /// Input bond indices associated with this record.
    fn bond_indices(&self) -> Vec<usize> {
        self.inner.bond_indices.clone()
    }
    #[getter]
    /// Mapping between input and output topology indices.
    fn topology_mapping(&self) -> TopologyMapping {
        TopologyMapping {
            inner: self.inner.topology_mapping.clone(),
        }
    }
    #[getter]
    /// Dispositions of input hydrogen atoms in this origin.
    fn hydrogen_dispositions(&self) -> Vec<MsReadyHydrogenDisposition> {
        self.inner
            .hydrogen_dispositions
            .iter()
            .cloned()
            .map(|inner| MsReadyHydrogenDisposition { inner })
            .collect()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Source and atom-mapping evidence for an excluded component.
pub struct MsReadyExclusion {
    pub(crate) inner: ck::MsReadyExclusion,
}
}
#[pymethods]
impl MsReadyExclusion {
    #[getter]
    /// Identifier of the exclusion source.
    fn source_id(&self) -> String {
        self.inner.source_id.clone()
    }
    #[getter]
    /// SHA-256 of the exclusion source.
    fn source_sha256(&self) -> &'static str {
        self.inner.source_sha256
    }
    #[getter]
    /// Source field used by the exclusion.
    fn source_field(&self) -> String {
        self.inner.source_field.clone()
    }
    #[getter]
    /// Exclusion template identifier, when present.
    fn template_id(&self) -> Option<String> {
        self.inner.template_id.clone()
    }
    #[getter]
    /// Exclusion adaptation identifier, when present.
    fn adaptation_id(&self) -> Option<String> {
        self.inner.adaptation_id.clone()
    }
    #[getter]
    /// Whether this exclusion is used for comparison only.
    fn comparison_only(&self) -> bool {
        self.inner.comparison_only
    }
    #[getter]
    /// Formula of the matched component.
    fn matched_formula(&self) -> String {
        self.inner.matched_formula.clone()
    }
    #[getter]
    /// Formal charge of the matched component.
    fn matched_formal_charge(&self) -> i32 {
        self.inner.matched_formal_charge
    }
    #[getter]
    /// Origin or declared provenance associated with this value.
    fn origin(&self) -> MsReadyOrigin {
        MsReadyOrigin {
            inner: self.inner.origin.clone(),
        }
    }
    #[getter]
    /// Atom index mappings retained for the exclusion match.
    fn atom_mappings(&self) -> Vec<Vec<usize>> {
        self.inner.atom_mappings.clone()
    }
    #[getter]
    /// Input hydrogen and parent index pairs folded in the match.
    fn folded_hydrogen_mappings(&self) -> Vec<(usize, usize)> {
        self.inner.folded_hydrogen_mappings.clone()
    }
    #[getter]
    /// Reason recorded for the exclusion.
    fn reason(&self) -> &'static str {
        self.inner.reason
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Recorded transformation and its input-indexed evidence.
pub struct MsReadyEvent {
    pub(crate) inner: ck::MsReadyEvent,
}
}
#[pymethods]
impl MsReadyEvent {
    #[getter]
    /// Native category of this event, failure or disposition.
    fn kind(&self) -> MsReadyEventKind {
        self.inner.kind.clone().into()
    }
    #[getter]
    /// Stage where the event or failure occurred.
    fn stage(&self) -> MsReadyStage {
        self.inner.stage.clone().into()
    }
    #[getter]
    /// Identifier of the applicable transformation rule.
    fn rule_id(&self) -> String {
        self.inner.rule_id.clone()
    }
    #[getter]
    /// Rule appearance order, when recorded.
    fn appearance_order(&self) -> Option<usize> {
        self.inner.appearance_order
    }
    #[getter]
    /// Input-indexed location associated with the evidence.
    fn location(&self) -> MsReadyLocation {
        MsReadyLocation {
            inner: self.inner.location.clone(),
        }
    }
    #[getter]
    /// Input atom index of the proton donor, when present.
    fn donor_input_row(&self) -> Option<usize> {
        self.inner.donor_input_row
    }
    #[getter]
    /// Input atom index of the proton acceptor, when present.
    fn acceptor_input_row(&self) -> Option<usize> {
        self.inner.acceptor_input_row
    }
    #[getter]
    /// Tagged proton carrier for this event.
    fn carrier(&self) -> MsReadyProtonCarrier {
        MsReadyProtonCarrier {
            inner: self.inner.carrier.clone(),
        }
    }
    #[getter]
    /// Change in hydrogen count during this event.
    fn delta_hydrogens(&self) -> i32 {
        self.inner.delta_hydrogens
    }
    #[getter]
    /// Change in formal charge during this event.
    fn delta_charge(&self) -> i32 {
        self.inner.delta_charge
    }
    #[getter]
    /// Input atom indices and their formal charge changes.
    fn atom_charge_deltas(&self) -> Vec<(usize, i8)> {
        self.inner.atom_charge_deltas.clone()
    }
    #[getter]
    /// Input atom indices and hydrogen counts before the event.
    fn hydrogen_counts_before(&self) -> Vec<(usize, u32)> {
        self.inner.hydrogen_counts_before.clone()
    }
    #[getter]
    /// Radical electron count before the event, when recorded.
    fn radical_electrons_before(&self) -> Option<u8> {
        self.inner.radical_electrons_before
    }
    #[getter]
    /// Radical electron count after the event, when recorded.
    fn radical_electrons_after(&self) -> Option<u8> {
        self.inner.radical_electrons_after
    }
    #[getter]
    /// Formula before the event.
    fn formula_before(&self) -> String {
        self.inner.formula_before.clone()
    }
    #[getter]
    /// Formula after the event.
    fn formula_after(&self) -> String {
        self.inner.formula_after.clone()
    }
    #[getter]
    /// Total formal charge before the event.
    fn total_charge_before(&self) -> i32 {
        self.inner.total_charge_before
    }
    #[getter]
    /// Total formal charge after the event.
    fn total_charge_after(&self) -> i32 {
        self.inner.total_charge_after
    }
    #[getter]
    /// Mapping between input and output topology indices.
    fn topology_mapping(&self) -> TopologyMapping {
        TopologyMapping {
            inner: self.inner.topology_mapping.clone(),
        }
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Warning code and message emitted during a run.
pub struct MsReadyWarning {
    pub(crate) inner: ck::MsReadyWarning,
}
}
#[pymethods]
impl MsReadyWarning {
    #[getter]
    /// Warning code.
    fn code(&self) -> String {
        self.inner.code.clone()
    }
    #[getter]
    /// Human-readable warning message.
    fn message(&self) -> String {
        self.inner.message.clone()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Disposition of one input hydrogen atom.
pub struct MsReadyHydrogenDisposition {
    pub(crate) inner: ck::MsReadyHydrogenDisposition,
}
}
#[pymethods]
impl MsReadyHydrogenDisposition {
    #[getter]
    /// Index of the corresponding input atom.
    fn input_atom_row(&self) -> usize {
        self.inner.input_atom_row
    }
    #[getter]
    /// Native category of this event, failure or disposition.
    fn kind(&self) -> MsReadyHydrogenDispositionKind {
        MsReadyHydrogenDispositionKind {
            inner: self.inner.kind.clone(),
        }
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Disposition of one input atom.
pub struct MsReadyAtomDisposition {
    pub(crate) inner: ck::MsReadyAtomDisposition,
}
}
#[pymethods]
impl MsReadyAtomDisposition {
    #[getter]
    /// Index of the corresponding input atom.
    fn input_atom_row(&self) -> usize {
        self.inner.input_atom_row
    }
    #[getter]
    /// Native category of this event, failure or disposition.
    fn kind(&self) -> MsReadyAtomDispositionKind {
        MsReadyAtomDispositionKind {
            inner: self.inner.kind.clone(),
        }
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Successful result variant and its products.
pub struct MsReadyStatus {
    pub(crate) inner: ck::MsReadyStatus,
}
}
#[pymethods]
impl MsReadyStatus {
    #[getter]
    /// Tag identifying the stored variant.
    fn tag(&self) -> MsReadyStatusTag {
        self.inner.tag().into()
    }
    #[getter]
    /// Deduplicated products in result order.
    fn products(&self) -> Vec<MsReadyProduct> {
        self.inner
            .products()
            .iter()
            .cloned()
            .map(|inner| MsReadyProduct { inner })
            .collect()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Tagged proton carrier and its optional isotope or input row.
pub struct MsReadyProtonCarrier {
    pub(crate) inner: ck::MsReadyProtonCarrier,
}
}
#[pymethods]
impl MsReadyProtonCarrier {
    #[getter]
    /// Tag identifying the stored variant.
    fn tag(&self) -> MsReadyProtonCarrierTag {
        self.inner.tag().into()
    }
    #[getter]
    /// Index of the corresponding input atom.
    fn input_atom_row(&self) -> Option<usize> {
        self.inner.input_atom_row()
    }
    #[getter]
    /// Isotope mass number, when present.
    fn isotope(&self) -> Option<u16> {
        self.inner.isotope()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Tagged hydrogen outcome and variant-specific indices.
pub struct MsReadyHydrogenDispositionKind {
    pub(crate) inner: ck::MsReadyHydrogenDispositionKind,
}
}
#[pymethods]
impl MsReadyHydrogenDispositionKind {
    #[getter]
    /// Tag identifying the stored variant.
    fn tag(&self) -> MsReadyHydrogenDispositionTag {
        self.inner.tag().into()
    }
    #[getter]
    /// Input parent atom index when applicable.
    fn input_parent_row(&self) -> Option<usize> {
        self.inner.input_parent_row()
    }
    #[getter]
    /// Output atom index when applicable.
    fn output_atom_row(&self) -> Option<usize> {
        self.inner.output_atom_row()
    }
    #[getter]
    /// Isotope mass number, when present.
    fn isotope(&self) -> Option<u16> {
        self.inner.isotope()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Tagged atom outcome and variant-specific indices.
pub struct MsReadyAtomDispositionKind {
    pub(crate) inner: ck::MsReadyAtomDispositionKind,
}
}
#[pymethods]
impl MsReadyAtomDispositionKind {
    #[getter]
    /// Tag identifying the stored variant.
    fn tag(&self) -> MsReadyAtomDispositionTag {
        self.inner.tag().into()
    }
    #[getter]
    /// Index of the retained product when applicable.
    fn product_index(&self) -> Option<usize> {
        self.inner.product_index()
    }
    #[getter]
    /// Index of the product origin when applicable.
    fn origin_index(&self) -> Option<usize> {
        self.inner.origin_index()
    }
    #[getter]
    /// Output atom index when applicable.
    fn output_atom_row(&self) -> Option<usize> {
        self.inner.output_atom_row()
    }
    #[getter]
    /// Input parent atom index when applicable.
    fn input_parent_row(&self) -> Option<usize> {
        self.inner.input_parent_row()
    }
    #[getter]
    /// Indices of matching exclusions when applicable.
    fn exclusion_indices(&self) -> Option<Vec<usize>> {
        self.inner.exclusion_indices().map(<[usize]>::to_vec)
    }
}

ck::project_configuration!(ck::MsReadyBatchParams);

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// One ordered batch input with a result or failure.
pub struct MsReadyBatchRecord {
    inner: ck::MsReadyBatchRecord,
}
}
#[pymethods]
impl MsReadyBatchRecord {
    #[getter]
    /// Zero-based index of the input record.
    fn index(&self) -> usize {
        self.inner.index
    }
    #[getter]
    /// Successful result for this record, or None.
    fn result(&self) -> Option<MsReadyResult> {
        self.inner
            .result
            .clone()
            .map(|inner| MsReadyResult { inner })
    }
    #[getter]
    #[doc = r#"{"role":"return_type","type":"MsReadyFailure | None"}"#]
    /// Failure for this record, or None.
    fn error(&self, py: Python<'_>) -> Option<Py<PyAny>> {
        self.inner.error.clone().map(|value| {
            msready_pyerr(py, value)
                .value(py)
                .clone()
                .into_any()
                .unbind()
        })
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Ordered MSReady batch records and success mask.
pub struct MsReadyBatchResult {
    inner: ck::MsReadyBatchResult,
}
}
#[pymethods]
impl MsReadyBatchResult {
    #[getter]
    /// Results and failures in input order.
    fn records(&self) -> Vec<MsReadyBatchRecord> {
        self.inner
            .records
            .iter()
            .cloned()
            .map(|inner| MsReadyBatchRecord { inner })
            .collect()
    }
    #[getter]
    /// True for each successful input or valid fingerprint.
    fn valid_mask(&self) -> Vec<bool> {
        self.inner.valid_mask.clone()
    }
}

crate::error_framework::error_projection! {record
#[doc = r#"{"role":"error_record"}"#]
pub struct MsReadyFailure { inner: ck::MsReadyFailure }
}
crate::error_framework::error_projection! {methods impl MsReadyFailure {
    /// Native subsystem that reported this failure.
    #[getter] fn domain(&self) -> &'static str { "MSReady" }
    #[getter] #[doc = r#"{"role":"error_payload"}"#]
    /// Native category of this event, failure or disposition.
    fn kind(&self) -> MsReadyFailureKind { self.inner.kind.into() }
    #[getter] #[doc = r#"{"role":"error_payload"}"#]
    /// Stage where the event or failure occurred.
    fn stage(&self) -> MsReadyStage { self.inner.stage.into() }
    /// Native context describing the failure.
    #[getter] fn context(&self) -> String { self.inner.context.clone() }
    #[getter] #[doc = r#"{"role":"error_payload"}"#]
    /// Original input snapshot, when available.
    fn original(&self) -> Option<MsReadyOriginal> { self.inner.original.clone().map(|inner| MsReadyOriginal { inner }) }
    #[getter] #[doc = r#"{"role":"error_payload"}"#]
    /// Original input links and accumulated diagnostic evidence.
    fn evidence(&self) -> MsReadyFailureEvidence { MsReadyFailureEvidence { inner: self.inner.evidence.clone() } }
    fn __str__(&self) -> String { self.inner.to_string() }
}}
pub(crate) fn msready_pyerr(py: Python<'_>, source: ck::MsReadyFailure) -> PyErr {
    match Py::new(py, MsReadyFailure { inner: source }) {
        Ok(value) => crate::error_framework::from_payload(value),
        Err(error) => error,
    }
}

#[pyfunction]
#[pyo3(signature = (smiles, params=None))]
/// Parse SMILES and derive detached MSReady products.
pub fn msready_from_smiles(
    py: Python<'_>,
    smiles: String,
    params: Option<&MsReadyParams>,
) -> PyResult<MsReadyResult> {
    let params = params
        .map(|value| value.to_rust(py))
        .transpose()?
        .unwrap_or_default();
    py.detach(move || ck::msready_from_smiles(&smiles, &params))
        .map(|inner| MsReadyResult { inner })
        .map_err(|error| msready_pyerr(py, error))
}

struct MsReadyBatchInput<'py>(Bound<'py, PyAny>);
impl<'a, 'py> FromPyObject<'a, 'py> for MsReadyBatchInput<'py> {
    type Error = PyErr;
    const INPUT_TYPE: pyo3::inspect::PyStaticExpr = type_hint_union!(
        <Py<MsReadyParams> as FromPyObject>::INPUT_TYPE,
        <Vec<Py<MsReadyParams>> as FromPyObject>::INPUT_TYPE
    );
    fn extract(value: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        Ok(Self(value.to_owned().into_bound()))
    }
}

#[pyfunction]
#[pyo3(signature = (smiles, params=None, *, execution=None))]
/// Derive ordered MSReady results and failures for SMILES inputs.
pub fn msready_from_smiles_list(
    py: Python<'_>,

    smiles: Vec<String>,

    params: Option<MsReadyBatchInput<'_>>,
    execution: Option<&MsReadyBatchParams>,
) -> PyResult<MsReadyBatchResult> {
    let params = match params.as_ref().map(|value| &value.0) {
        None => ck::MsReadyBatchInputParams::Shared(ck::MsReadyParams::default()),
        Some(value) if value.is_instance_of::<MsReadyParams>() => {
            ck::MsReadyBatchInputParams::Shared(
                value.extract::<PyRef<'_, MsReadyParams>>()?.to_rust(py)?,
            )
        }
        Some(value) => {
            let values = value.extract::<Vec<Py<MsReadyParams>>>()?;
            ck::MsReadyBatchInputParams::PerInput(
                values
                    .iter()
                    .map(|value| value.borrow(py).to_rust(py))
                    .collect::<PyResult<Vec<_>>>()?,
            )
        }
    };
    let execution = execution
        .map(|value| value.to_rust(py))
        .transpose()?
        .unwrap_or_default();
    py.detach(move || ck::msready_from_smiles_list(&smiles, &params, &execution))
        .map(|inner| MsReadyBatchResult { inner })
        .map_err(|error| crate::batch_errors::BatchValidationError::from_rust(error))
}

#[pymethods]
impl crate::native::Molecule {
    /// Derive detached MSReady products using the default profile settings.
    fn with_msready(&self, py: Python<'_>) -> PyResult<MsReadyResult> {
        let molecule = self.inner.clone();
        py.detach(move || molecule.with_msready())
            .map(|inner| MsReadyResult { inner })
            .map_err(|error| msready_pyerr(py, error))
    }
    /// Derive detached MSReady products using explicit profile settings.
    fn with_msready_with_params(
        &self,
        py: Python<'_>,
        params: &MsReadyParams,
    ) -> PyResult<MsReadyResult> {
        let molecule = self.inner.clone();
        let params = params.to_rust(py)?;
        py.detach(move || molecule.with_msready_with_params(&params))
            .map(|inner| MsReadyResult { inner })
            .map_err(|error| msready_pyerr(py, error))
    }
}
