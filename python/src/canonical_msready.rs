//! Complete readonly projection of Native MSReady values.
use crate::canonical_detached_blocks::TopologyBlock;
use crate::canonical_mapping_values::TopologyMapping;
use crate::canonical_property_values::MoleculeProperties;
use crate::canonical_values::SmilesWriteParams;
use ::cosmolkit as ck;
use pyo3::{exceptions::PyValueError, prelude::*, types::PyBytes};
#[cfg(feature = "stubgen")]
use pyo3_stub_gen::derive::{
    gen_stub_pyclass, gen_stub_pyclass_enum, gen_stub_pyfunction, gen_stub_pymethods,
};

pyo3::create_exception!(cosmolkit, MsReadyFailure, PyValueError);

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MsReadyStage {
    Input,
    Validation,
    Disconnection,
    Exclusion,
    Normalization,
    Finalization,
    Identifier,
    Accounting,
}
impl From<ck::MsReadyStage> for MsReadyStage {
    fn from(value: ck::MsReadyStage) -> Self {
        match value {
            ck::MsReadyStage::Input => Self::Input,
            ck::MsReadyStage::Validation => Self::Validation,
            ck::MsReadyStage::Disconnection => Self::Disconnection,
            ck::MsReadyStage::Exclusion => Self::Exclusion,
            ck::MsReadyStage::Normalization => Self::Normalization,
            ck::MsReadyStage::Finalization => Self::Finalization,
            ck::MsReadyStage::Identifier => Self::Identifier,
            ck::MsReadyStage::Accounting => Self::Accounting,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MsReadyFailureKind {
    InvalidInput,
    InvalidValence,
    UnsupportedChemistry,
    UnsupportedIdentifier,
    InvariantViolation,
    OwnerError,
    TransformationLimit,
    TransformationCycle,
}
impl From<ck::MsReadyFailureKind> for MsReadyFailureKind {
    fn from(value: ck::MsReadyFailureKind) -> Self {
        match value {
            ck::MsReadyFailureKind::InvalidInput => Self::InvalidInput,
            ck::MsReadyFailureKind::InvalidValence => Self::InvalidValence,
            ck::MsReadyFailureKind::UnsupportedChemistry => Self::UnsupportedChemistry,
            ck::MsReadyFailureKind::UnsupportedIdentifier => Self::UnsupportedIdentifier,
            ck::MsReadyFailureKind::InvariantViolation => Self::InvariantViolation,
            ck::MsReadyFailureKind::OwnerError => Self::OwnerError,
            ck::MsReadyFailureKind::TransformationLimit => Self::TransformationLimit,
            ck::MsReadyFailureKind::TransformationCycle => Self::TransformationCycle,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MsReadyEventKind {
    ParserRadicalInitialization,
    AlkaliDisconnection,
    GroupRewrite,
    InternalProtonTransfer,
    ReservoirDeprotonation,
    ReservoirProtonation,
    LabelledReservoirBlocked,
}
impl From<ck::MsReadyEventKind> for MsReadyEventKind {
    fn from(value: ck::MsReadyEventKind) -> Self {
        match value {
            ck::MsReadyEventKind::ParserRadicalInitialization => Self::ParserRadicalInitialization,
            ck::MsReadyEventKind::AlkaliDisconnection => Self::AlkaliDisconnection,
            ck::MsReadyEventKind::GroupRewrite => Self::GroupRewrite,
            ck::MsReadyEventKind::InternalProtonTransfer => Self::InternalProtonTransfer,
            ck::MsReadyEventKind::ReservoirDeprotonation => Self::ReservoirDeprotonation,
            ck::MsReadyEventKind::ReservoirProtonation => Self::ReservoirProtonation,
            ck::MsReadyEventKind::LabelledReservoirBlocked => Self::LabelledReservoirBlocked,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MsReadyStatusTag {
    Products,
    NoEligibleComponent,
}
impl From<ck::MsReadyStatusTag> for MsReadyStatusTag {
    fn from(value: ck::MsReadyStatusTag) -> Self {
        match value {
            ck::MsReadyStatusTag::Products => Self::Products,
            ck::MsReadyStatusTag::NoEligibleComponent => Self::NoEligibleComponent,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MsReadyProtonCarrierTag {
    InferredOrdinary,
    BracketOrdinary,
    ExplicitAtom,
    TrackedIsotope,
    Reservoir,
    NoCarrier,
}
impl From<ck::MsReadyProtonCarrierTag> for MsReadyProtonCarrierTag {
    fn from(value: ck::MsReadyProtonCarrierTag) -> Self {
        match value {
            ck::MsReadyProtonCarrierTag::InferredOrdinary => Self::InferredOrdinary,
            ck::MsReadyProtonCarrierTag::BracketOrdinary => Self::BracketOrdinary,
            ck::MsReadyProtonCarrierTag::ExplicitAtom => Self::ExplicitAtom,
            ck::MsReadyProtonCarrierTag::TrackedIsotope => Self::TrackedIsotope,
            ck::MsReadyProtonCarrierTag::Reservoir => Self::Reservoir,
            ck::MsReadyProtonCarrierTag::NoCarrier => Self::NoCarrier,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MsReadyHydrogenDispositionTag {
    FoldedInto,
    Retained,
    RetainedIsotope,
    DeletedToReservoir,
}
impl From<ck::MsReadyHydrogenDispositionTag> for MsReadyHydrogenDispositionTag {
    fn from(value: ck::MsReadyHydrogenDispositionTag) -> Self {
        match value {
            ck::MsReadyHydrogenDispositionTag::FoldedInto => Self::FoldedInto,
            ck::MsReadyHydrogenDispositionTag::Retained => Self::Retained,
            ck::MsReadyHydrogenDispositionTag::RetainedIsotope => Self::RetainedIsotope,
            ck::MsReadyHydrogenDispositionTag::DeletedToReservoir => Self::DeletedToReservoir,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum MsReadyAtomDispositionTag {
    Retained,
    FoldedHydrogen,
    DeletedToReservoir,
    Excluded,
}
impl From<ck::MsReadyAtomDispositionTag> for MsReadyAtomDispositionTag {
    fn from(value: ck::MsReadyAtomDispositionTag) -> Self {
        match value {
            ck::MsReadyAtomDispositionTag::Retained => Self::Retained,
            ck::MsReadyAtomDispositionTag::FoldedHydrogen => Self::FoldedHydrogen,
            ck::MsReadyAtomDispositionTag::DeletedToReservoir => Self::DeletedToReservoir,
            ck::MsReadyAtomDispositionTag::Excluded => Self::Excluded,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyLocation {
    pub(crate) inner: ck::MsReadyLocation,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyLocation {
    #[getter]
    fn input_component(&self) -> Option<usize> {
        self.inner.input_component
    }
    #[getter]
    fn component_index(&self) -> Option<usize> {
        self.inner.component_index
    }
    #[getter]
    fn rule_id(&self) -> Option<String> {
        self.inner.rule_id.clone()
    }
    #[getter]
    fn atom_indices(&self) -> Vec<usize> {
        self.inner.atom_indices.clone()
    }
    #[getter]
    fn bond_indices(&self) -> Vec<usize> {
        self.inner.bond_indices.clone()
    }
    #[getter]
    fn owner_category(&self) -> Option<String> {
        self.inner.owner_category.clone()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyInputLink {
    pub(crate) inner: ck::MsReadyInputLink,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyInputLink {
    #[getter]
    fn record_id(&self) -> Option<String> {
        self.inner.record_id.clone()
    }
    #[getter]
    fn original_smiles(&self) -> Option<String> {
        self.inner.original_smiles.clone()
    }
    #[getter]
    fn source_smiles(&self) -> Option<String> {
        self.inner.source_smiles.clone()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyFailureEvidence {
    pub(crate) inner: ck::MsReadyFailureEvidence,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyFailureEvidence {
    #[getter]
    fn input_link(&self) -> MsReadyInputLink {
        MsReadyInputLink {
            inner: self.inner.input_link.clone(),
        }
    }
    #[getter]
    fn location(&self) -> MsReadyLocation {
        MsReadyLocation {
            inner: self.inner.location.clone(),
        }
    }
    #[getter]
    fn exclusions(&self) -> Vec<MsReadyExclusion> {
        self.inner
            .exclusions
            .iter()
            .cloned()
            .map(|inner| MsReadyExclusion { inner })
            .collect()
    }
    #[getter]
    fn events(&self) -> Vec<MsReadyEvent> {
        self.inner
            .events
            .iter()
            .cloned()
            .map(|inner| MsReadyEvent { inner })
            .collect()
    }
    #[getter]
    fn warnings(&self) -> Vec<MsReadyWarning> {
        self.inner
            .warnings
            .iter()
            .cloned()
            .map(|inner| MsReadyWarning { inner })
            .collect()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyParams {
    pub(crate) inner: ck::MsReadyParams,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyParams {
    #[new]
    #[pyo3(signature = (*, record_id=None, original_smiles=None, max_edits=1024, max_matches_per_sweep=4096))]
    fn new(
        record_id: Option<String>,
        original_smiles: Option<String>,
        max_edits: usize,
        max_matches_per_sweep: usize,
    ) -> Self {
        Self {
            inner: ck::MsReadyParams {
                record_id,
                original_smiles,
                max_edits,
                max_matches_per_sweep,
            },
        }
    }
    #[getter]
    fn record_id(&self) -> Option<String> {
        self.inner.record_id.clone()
    }
    #[getter]
    fn original_smiles(&self) -> Option<String> {
        self.inner.original_smiles.clone()
    }
    #[getter]
    fn max_edits(&self) -> usize {
        self.inner.max_edits
    }
    #[getter]
    fn max_matches_per_sweep(&self) -> usize {
        self.inner.max_matches_per_sweep
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyOriginal {
    pub(crate) inner: ck::MsReadyOriginal,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyOriginal {
    #[getter]
    fn topology(&self) -> TopologyBlock {
        TopologyBlock {
            inner: self.inner.topology.clone(),
        }
    }
    #[getter]
    fn properties(&self) -> MoleculeProperties {
        MoleculeProperties {
            inner: self.inner.properties.clone(),
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyRunInfo {
    pub(crate) inner: ck::MsReadyRunInfo,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyRunInfo {
    #[getter]
    fn profile_id(&self) -> &'static str {
        self.inner.profile_id
    }
    #[getter]
    fn profile_version(&self) -> &'static str {
        self.inner.profile_version
    }
    #[getter]
    fn behavior(&self) -> &'static str {
        self.inner.behavior
    }
    #[getter]
    fn rule_sha256(&self) -> &'static str {
        self.inner.rule_sha256
    }
    #[getter]
    fn exclusion_sha256(&self) -> &'static str {
        self.inner.exclusion_sha256
    }
    #[getter]
    fn exclusion_variants_sha256(&self) -> &'static str {
        self.inner.exclusion_variants_sha256
    }
    #[getter]
    fn nitrate_templates_sha256(&self) -> &'static str {
        self.inner.nitrate_templates_sha256
    }
    #[getter]
    fn inchi_engine_version(&self) -> &'static str {
        self.inner.inchi_engine_version
    }
    #[getter]
    fn writer_params(&self) -> SmilesWriteParams {
        SmilesWriteParams {
            inner: self.inner.writer_params.clone(),
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyResult {
    pub(crate) inner: ck::MsReadyResult,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyResult {
    #[getter]
    fn original(&self) -> MsReadyOriginal {
        MsReadyOriginal {
            inner: self.inner.original.clone(),
        }
    }
    #[getter]
    fn input_link(&self) -> MsReadyInputLink {
        MsReadyInputLink {
            inner: self.inner.input_link.clone(),
        }
    }
    #[getter]
    fn run_info(&self) -> MsReadyRunInfo {
        MsReadyRunInfo {
            inner: self.inner.run_info.clone(),
        }
    }
    #[getter]
    fn status(&self) -> MsReadyStatus {
        MsReadyStatus {
            inner: self.inner.status.clone(),
        }
    }
    #[getter]
    fn exclusions(&self) -> Vec<MsReadyExclusion> {
        self.inner
            .exclusions
            .iter()
            .cloned()
            .map(|inner| MsReadyExclusion { inner })
            .collect()
    }
    #[getter]
    fn events(&self) -> Vec<MsReadyEvent> {
        self.inner
            .events
            .iter()
            .cloned()
            .map(|inner| MsReadyEvent { inner })
            .collect()
    }
    #[getter]
    fn warnings(&self) -> Vec<MsReadyWarning> {
        self.inner
            .warnings
            .iter()
            .cloned()
            .map(|inner| MsReadyWarning { inner })
            .collect()
    }
    #[getter]
    fn atom_dispositions(&self) -> Vec<MsReadyAtomDisposition> {
        self.inner
            .atom_dispositions
            .iter()
            .cloned()
            .map(|inner| MsReadyAtomDisposition { inner })
            .collect()
    }
    #[getter]
    fn products(&self) -> Vec<MsReadyProduct> {
        self.inner
            .products()
            .iter()
            .cloned()
            .map(|inner| MsReadyProduct { inner })
            .collect()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyProduct {
    pub(crate) inner: ck::MsReadyProduct,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyProduct {
    #[getter]
    fn topology(&self) -> TopologyBlock {
        TopologyBlock {
            inner: self.inner.topology.clone(),
        }
    }
    #[getter]
    fn canonical_smiles(&self) -> String {
        self.inner.canonical_smiles.clone()
    }
    #[getter]
    fn inchi(&self) -> String {
        self.inner.inchi.clone()
    }
    #[getter]
    fn inchi_key(&self) -> String {
        self.inner.inchi_key.clone()
    }
    #[getter]
    fn identifier(&self) -> MsReadyIdentifierDiagnostics {
        MsReadyIdentifierDiagnostics {
            inner: self.inner.identifier.clone(),
        }
    }
    #[getter]
    fn formula(&self) -> String {
        self.inner.formula.clone()
    }
    #[getter]
    fn isotope_composition(&self) -> Vec<MsReadyCompositionEntry> {
        self.inner
            .isotope_composition
            .iter()
            .cloned()
            .map(|inner| MsReadyCompositionEntry { inner })
            .collect()
    }
    #[getter]
    fn formal_charge(&self) -> i32 {
        self.inner.formal_charge
    }
    #[getter]
    fn neutral_atom_mass(&self) -> f64 {
        self.inner.neutral_atom_mass
    }
    #[getter]
    fn origins(&self) -> Vec<MsReadyOrigin> {
        self.inner
            .origins
            .iter()
            .cloned()
            .map(|inner| MsReadyOrigin { inner })
            .collect()
    }
    #[getter]
    fn multiplicity(&self) -> usize {
        self.inner.multiplicity
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyIdentifierDiagnostics {
    pub(crate) inner: ck::MsReadyIdentifierDiagnostics,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyIdentifierDiagnostics {
    #[getter]
    fn engine_version(&self) -> &'static str {
        self.inner.engine_version
    }
    #[getter]
    fn return_code(&self) -> i32 {
        self.inner.return_code
    }
    #[getter]
    fn message<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.message)
    }
    #[getter]
    fn log<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.log)
    }
    #[getter]
    fn diagnostics(&self) -> Vec<String> {
        self.inner.diagnostics.clone()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyCompositionEntry {
    pub(crate) inner: ck::MsReadyCompositionEntry,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyCompositionEntry {
    #[getter]
    fn atomic_number(&self) -> u8 {
        self.inner.atomic_number
    }
    #[getter]
    fn isotope(&self) -> Option<u16> {
        self.inner.isotope
    }
    #[getter]
    fn count(&self) -> u32 {
        self.inner.count
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyOrigin {
    pub(crate) inner: ck::MsReadyOrigin,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyOrigin {
    #[getter]
    fn input_component(&self) -> usize {
        self.inner.input_component
    }
    #[getter]
    fn component_index(&self) -> usize {
        self.inner.component_index
    }
    #[getter]
    fn final_component_index(&self) -> usize {
        self.inner.final_component_index
    }
    #[getter]
    fn atom_indices(&self) -> Vec<usize> {
        self.inner.atom_indices.clone()
    }
    #[getter]
    fn bond_indices(&self) -> Vec<usize> {
        self.inner.bond_indices.clone()
    }
    #[getter]
    fn topology_mapping(&self) -> TopologyMapping {
        TopologyMapping {
            inner: self.inner.topology_mapping.clone(),
        }
    }
    #[getter]
    fn hydrogen_dispositions(&self) -> Vec<MsReadyHydrogenDisposition> {
        self.inner
            .hydrogen_dispositions
            .iter()
            .cloned()
            .map(|inner| MsReadyHydrogenDisposition { inner })
            .collect()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyExclusion {
    pub(crate) inner: ck::MsReadyExclusion,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyExclusion {
    #[getter]
    fn source_id(&self) -> String {
        self.inner.source_id.clone()
    }
    #[getter]
    fn source_sha256(&self) -> &'static str {
        self.inner.source_sha256
    }
    #[getter]
    fn source_field(&self) -> String {
        self.inner.source_field.clone()
    }
    #[getter]
    fn template_id(&self) -> Option<String> {
        self.inner.template_id.clone()
    }
    #[getter]
    fn adaptation_id(&self) -> Option<String> {
        self.inner.adaptation_id.clone()
    }
    #[getter]
    fn comparison_only(&self) -> bool {
        self.inner.comparison_only
    }
    #[getter]
    fn matched_formula(&self) -> String {
        self.inner.matched_formula.clone()
    }
    #[getter]
    fn matched_formal_charge(&self) -> i32 {
        self.inner.matched_formal_charge
    }
    #[getter]
    fn origin(&self) -> MsReadyOrigin {
        MsReadyOrigin {
            inner: self.inner.origin.clone(),
        }
    }
    #[getter]
    fn atom_mappings(&self) -> Vec<Vec<usize>> {
        self.inner.atom_mappings.clone()
    }
    #[getter]
    fn folded_hydrogen_mappings(&self) -> Vec<(usize, usize)> {
        self.inner.folded_hydrogen_mappings.clone()
    }
    #[getter]
    fn reason(&self) -> &'static str {
        self.inner.reason
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyEvent {
    pub(crate) inner: ck::MsReadyEvent,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyEvent {
    #[getter]
    fn kind(&self) -> MsReadyEventKind {
        self.inner.kind.clone().into()
    }
    #[getter]
    fn stage(&self) -> MsReadyStage {
        self.inner.stage.clone().into()
    }
    #[getter]
    fn rule_id(&self) -> String {
        self.inner.rule_id.clone()
    }
    #[getter]
    fn appearance_order(&self) -> Option<usize> {
        self.inner.appearance_order
    }
    #[getter]
    fn location(&self) -> MsReadyLocation {
        MsReadyLocation {
            inner: self.inner.location.clone(),
        }
    }
    #[getter]
    fn donor_input_row(&self) -> Option<usize> {
        self.inner.donor_input_row
    }
    #[getter]
    fn acceptor_input_row(&self) -> Option<usize> {
        self.inner.acceptor_input_row
    }
    #[getter]
    fn carrier(&self) -> MsReadyProtonCarrier {
        MsReadyProtonCarrier {
            inner: self.inner.carrier.clone(),
        }
    }
    #[getter]
    fn delta_hydrogens(&self) -> i32 {
        self.inner.delta_hydrogens
    }
    #[getter]
    fn delta_charge(&self) -> i32 {
        self.inner.delta_charge
    }
    #[getter]
    fn atom_charge_deltas(&self) -> Vec<(usize, i8)> {
        self.inner.atom_charge_deltas.clone()
    }
    #[getter]
    fn hydrogen_counts_before(&self) -> Vec<(usize, u32)> {
        self.inner.hydrogen_counts_before.clone()
    }
    #[getter]
    fn radical_electrons_before(&self) -> Option<u8> {
        self.inner.radical_electrons_before
    }
    #[getter]
    fn radical_electrons_after(&self) -> Option<u8> {
        self.inner.radical_electrons_after
    }
    #[getter]
    fn formula_before(&self) -> String {
        self.inner.formula_before.clone()
    }
    #[getter]
    fn formula_after(&self) -> String {
        self.inner.formula_after.clone()
    }
    #[getter]
    fn total_charge_before(&self) -> i32 {
        self.inner.total_charge_before
    }
    #[getter]
    fn total_charge_after(&self) -> i32 {
        self.inner.total_charge_after
    }
    #[getter]
    fn topology_mapping(&self) -> TopologyMapping {
        TopologyMapping {
            inner: self.inner.topology_mapping.clone(),
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyWarning {
    pub(crate) inner: ck::MsReadyWarning,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyWarning {
    #[getter]
    fn code(&self) -> String {
        self.inner.code.clone()
    }
    #[getter]
    fn message(&self) -> String {
        self.inner.message.clone()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyHydrogenDisposition {
    pub(crate) inner: ck::MsReadyHydrogenDisposition,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyHydrogenDisposition {
    #[getter]
    fn input_atom_row(&self) -> usize {
        self.inner.input_atom_row
    }
    #[getter]
    fn kind(&self) -> MsReadyHydrogenDispositionKind {
        MsReadyHydrogenDispositionKind {
            inner: self.inner.kind.clone(),
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyAtomDisposition {
    pub(crate) inner: ck::MsReadyAtomDisposition,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyAtomDisposition {
    #[getter]
    fn input_atom_row(&self) -> usize {
        self.inner.input_atom_row
    }
    #[getter]
    fn kind(&self) -> MsReadyAtomDispositionKind {
        MsReadyAtomDispositionKind {
            inner: self.inner.kind.clone(),
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyStatus {
    pub(crate) inner: ck::MsReadyStatus,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyStatus {
    #[getter]
    fn tag(&self) -> MsReadyStatusTag {
        self.inner.tag().into()
    }
    #[getter]
    fn products(&self) -> Vec<MsReadyProduct> {
        self.inner
            .products()
            .iter()
            .cloned()
            .map(|inner| MsReadyProduct { inner })
            .collect()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyProtonCarrier {
    pub(crate) inner: ck::MsReadyProtonCarrier,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyProtonCarrier {
    #[getter]
    fn tag(&self) -> MsReadyProtonCarrierTag {
        self.inner.tag().into()
    }
    #[getter]
    fn input_atom_row(&self) -> Option<usize> {
        self.inner.input_atom_row()
    }
    #[getter]
    fn isotope(&self) -> Option<u16> {
        self.inner.isotope()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyHydrogenDispositionKind {
    pub(crate) inner: ck::MsReadyHydrogenDispositionKind,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyHydrogenDispositionKind {
    #[getter]
    fn tag(&self) -> MsReadyHydrogenDispositionTag {
        self.inner.tag().into()
    }
    #[getter]
    fn input_parent_row(&self) -> Option<usize> {
        self.inner.input_parent_row()
    }
    #[getter]
    fn output_atom_row(&self) -> Option<usize> {
        self.inner.output_atom_row()
    }
    #[getter]
    fn isotope(&self) -> Option<u16> {
        self.inner.isotope()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyAtomDispositionKind {
    pub(crate) inner: ck::MsReadyAtomDispositionKind,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyAtomDispositionKind {
    #[getter]
    fn tag(&self) -> MsReadyAtomDispositionTag {
        self.inner.tag().into()
    }
    #[getter]
    fn product_index(&self) -> Option<usize> {
        self.inner.product_index()
    }
    #[getter]
    fn origin_index(&self) -> Option<usize> {
        self.inner.origin_index()
    }
    #[getter]
    fn output_atom_row(&self) -> Option<usize> {
        self.inner.output_atom_row()
    }
    #[getter]
    fn input_parent_row(&self) -> Option<usize> {
        self.inner.input_parent_row()
    }
    #[getter]
    fn exclusion_indices(&self) -> Option<Vec<usize>> {
        self.inner.exclusion_indices().map(<[usize]>::to_vec)
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyBatchParams {
    pub(crate) inner: ck::MsReadyBatchParams,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyBatchParams {
    #[new]
    #[pyo3(signature = (*, n_jobs=None, progress_bar=false))]
    fn new(n_jobs: Option<usize>, progress_bar: bool) -> Self {
        Self {
            inner: ck::MsReadyBatchParams {
                n_jobs,
                progress_bar,
            },
        }
    }
    #[getter]
    fn n_jobs(&self) -> Option<usize> {
        self.inner.n_jobs
    }
    #[getter]
    fn progress_bar(&self) -> bool {
        self.inner.progress_bar
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyBatchRecord {
    inner: ck::MsReadyBatchRecord,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pymethods]
impl MsReadyBatchRecord {
    #[getter]
    fn index(&self) -> usize {
        self.inner.index
    }
    #[getter]
    fn result(&self) -> Option<MsReadyResult> {
        self.inner
            .result
            .clone()
            .map(|inner| MsReadyResult { inner })
    }
    #[getter]
    #[gen_stub(override_return_type(type_repr = "MsReadyFailure | None"))]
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

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct MsReadyBatchResult {
    inner: ck::MsReadyBatchResult,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl MsReadyBatchResult {
    #[getter]
    fn records(&self) -> Vec<MsReadyBatchRecord> {
        self.inner
            .records
            .iter()
            .cloned()
            .map(|inner| MsReadyBatchRecord { inner })
            .collect()
    }
    #[getter]
    fn valid_mask(&self) -> Vec<bool> {
        self.inner.valid_mask.clone()
    }
}

pub(crate) fn msready_pyerr(py: Python<'_>, source: ck::MsReadyFailure) -> PyErr {
    let error = MsReadyFailure::new_err(source.to_string());
    let set = || -> PyResult<()> {
        let object = error.value(py);
        object.setattr("domain", "MSReady")?;
        object.setattr("kind", MsReadyFailureKind::from(source.kind))?;
        object.setattr("stage", MsReadyStage::from(source.stage))?;
        object.setattr("context", source.context.clone())?;
        object.setattr(
            "original",
            source
                .original
                .clone()
                .map(|inner| MsReadyOriginal { inner }),
        )?;
        object.setattr(
            "evidence",
            MsReadyFailureEvidence {
                inner: source.evidence.clone(),
            },
        )?;
        Ok(())
    };
    match set() {
        Ok(()) => error,
        Err(error) => error,
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyfunction)]
#[pyfunction]
#[pyo3(signature = (smiles, params=None))]
fn msready_from_smiles(
    py: Python<'_>,
    smiles: String,
    params: Option<&MsReadyParams>,
) -> PyResult<MsReadyResult> {
    let params = params.map_or_else(ck::MsReadyParams::default, |value| value.inner.clone());
    py.detach(move || ck::msready_from_smiles(&smiles, &params))
        .map(|inner| MsReadyResult { inner })
        .map_err(|error| msready_pyerr(py, error))
}

#[cfg_attr(feature = "stubgen", gen_stub_pyfunction)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pyfunction]
#[pyo3(signature = (smiles, params=None, *, execution=None))]
fn msready_from_smiles_list(
    py: Python<'_>,
    #[gen_stub(override_type(type_repr="typing.Sequence[builtins.str]", imports=("typing", "builtins")))]
    smiles: Vec<String>,
    #[gen_stub(override_type(type_repr="MsReadyParams | typing.Sequence[MsReadyParams] | None", imports=("typing")))]
    params: Option<&Bound<'_, PyAny>>,
    execution: Option<&MsReadyBatchParams>,
) -> PyResult<MsReadyBatchResult> {
    let params = match params {
        None => ck::MsReadyBatchInputParams::Shared(ck::MsReadyParams::default()),
        Some(value) if value.is_instance_of::<MsReadyParams>() => {
            ck::MsReadyBatchInputParams::Shared(
                value.extract::<PyRef<'_, MsReadyParams>>()?.inner.clone(),
            )
        }
        Some(value) => {
            let values = value.extract::<Vec<Py<MsReadyParams>>>()?;
            ck::MsReadyBatchInputParams::PerInput(
                values
                    .iter()
                    .map(|value| value.borrow(py).inner.clone())
                    .collect(),
            )
        }
    };
    let execution =
        execution.map_or_else(ck::MsReadyBatchParams::default, |value| value.inner.clone());
    py.detach(move || ck::msready_from_smiles_list(&smiles, &params, &execution))
        .map(|inner| MsReadyBatchResult { inner })
        .map_err(|error| crate::canonical_batch::batch_error(py, error))
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("MsReadyFailure", module.py().get_type::<MsReadyFailure>())?;
    module.add_class::<MsReadyStage>()?;
    module.add_class::<MsReadyFailureKind>()?;
    module.add_class::<MsReadyEventKind>()?;
    module.add_class::<MsReadyStatusTag>()?;
    module.add_class::<MsReadyProtonCarrierTag>()?;
    module.add_class::<MsReadyHydrogenDispositionTag>()?;
    module.add_class::<MsReadyAtomDispositionTag>()?;
    module.add_class::<MsReadyLocation>()?;
    module.add_class::<MsReadyInputLink>()?;
    module.add_class::<MsReadyFailureEvidence>()?;
    module.add_class::<MsReadyParams>()?;
    module.add_class::<MsReadyOriginal>()?;
    module.add_class::<MsReadyRunInfo>()?;
    module.add_class::<MsReadyResult>()?;
    module.add_class::<MsReadyProduct>()?;
    module.add_class::<MsReadyIdentifierDiagnostics>()?;
    module.add_class::<MsReadyCompositionEntry>()?;
    module.add_class::<MsReadyOrigin>()?;
    module.add_class::<MsReadyExclusion>()?;
    module.add_class::<MsReadyEvent>()?;
    module.add_class::<MsReadyWarning>()?;
    module.add_class::<MsReadyHydrogenDisposition>()?;
    module.add_class::<MsReadyAtomDisposition>()?;
    module.add_class::<MsReadyStatus>()?;
    module.add_class::<MsReadyProtonCarrier>()?;
    module.add_class::<MsReadyHydrogenDispositionKind>()?;
    module.add_class::<MsReadyAtomDispositionKind>()?;
    module.add_class::<MsReadyBatchParams>()?;
    module.add_class::<MsReadyBatchRecord>()?;
    module.add_class::<MsReadyBatchResult>()?;
    module.add_function(wrap_pyfunction!(msready_from_smiles, module)?)?;
    module.add_function(wrap_pyfunction!(msready_from_smiles_list, module)?)?;
    Ok(())
}
