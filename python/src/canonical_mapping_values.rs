//! Immutable snapshots of canonical topology mappings.
use ::cosmolkit as ck;
use pyo3::prelude::*;
#[cfg(feature = "stubgen")]
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct AtomMapping {
    pub(crate) inner: ck::AtomMapping,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl AtomMapping {
    #[getter]
    fn old_to_new(&self) -> Vec<Option<usize>> {
        self.inner
            .old_to_new()
            .iter()
            .map(|id| id.map(ck::AtomId::index))
            .collect()
    }
    #[getter]
    fn new_to_old(&self) -> Vec<Option<usize>> {
        self.inner
            .new_to_old()
            .iter()
            .map(|id| id.map(ck::AtomId::index))
            .collect()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct BondMapping {
    pub(crate) inner: ck::BondMapping,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl BondMapping {
    #[getter]
    fn old_to_new(&self) -> Vec<Option<usize>> {
        self.inner
            .old_to_new()
            .iter()
            .map(|id| id.map(ck::BondId::index))
            .collect()
    }
    #[getter]
    fn new_to_old(&self) -> Vec<Option<usize>> {
        self.inner
            .new_to_old()
            .iter()
            .map(|id| id.map(ck::BondId::index))
            .collect()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct TopologyMapping {
    pub(crate) inner: ck::TopologyMapping,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl TopologyMapping {
    #[getter]
    fn atoms(&self) -> AtomMapping {
        AtomMapping {
            inner: self.inner.atoms.clone(),
        }
    }
    #[getter]
    fn bonds(&self) -> BondMapping {
        BondMapping {
            inner: self.inner.bonds.clone(),
        }
    }
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<AtomMapping>()?;
    module.add_class::<BondMapping>()?;
    module.add_class::<TopologyMapping>()?;
    Ok(())
}
