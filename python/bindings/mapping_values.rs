//! Immutable snapshots of canonical topology mappings.
use ::cosmolkit as ck;
use pyo3::prelude::*;

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Mapping between input and output atom indices.
pub struct AtomMapping {
    pub(crate) inner: ck::AtomMapping,
}
}
#[pymethods]
impl AtomMapping {
    #[getter]
    /// Input index to output index, with None for removed entries.
    fn old_to_new(&self) -> Vec<Option<usize>> {
        self.inner
            .old_to_new()
            .iter()
            .map(|id| id.map(ck::AtomId::index))
            .collect()
    }
    #[getter]
    /// Output index to input index, with None for new entries.
    fn new_to_old(&self) -> Vec<Option<usize>> {
        self.inner
            .new_to_old()
            .iter()
            .map(|id| id.map(ck::AtomId::index))
            .collect()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Mapping between input and output bond indices.
pub struct BondMapping {
    pub(crate) inner: ck::BondMapping,
}
}
#[pymethods]
impl BondMapping {
    #[getter]
    /// Input index to output index, with None for removed entries.
    fn old_to_new(&self) -> Vec<Option<usize>> {
        self.inner
            .old_to_new()
            .iter()
            .map(|id| id.map(ck::BondId::index))
            .collect()
    }
    #[getter]
    /// Output index to input index, with None for new entries.
    fn new_to_old(&self) -> Vec<Option<usize>> {
        self.inner
            .new_to_old()
            .iter()
            .map(|id| id.map(ck::BondId::index))
            .collect()
    }
}

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Atom and bond index mappings for a topology transformation.
pub struct TopologyMapping {
    pub(crate) inner: ck::TopologyMapping,
}
}
#[pymethods]
impl TopologyMapping {
    #[getter]
    /// Atom index mapping.
    fn atoms(&self) -> AtomMapping {
        AtomMapping {
            inner: self.inner.atoms.clone(),
        }
    }
    #[getter]
    /// Bond index mapping.
    fn bonds(&self) -> BondMapping {
        BondMapping {
            inner: self.inner.bonds.clone(),
        }
    }
}
