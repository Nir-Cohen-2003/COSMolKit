//! Source-owned Morgan selectors and configuration, without fingerprint logic.
use crate::fingerprint_providers::AtomPairAtomInvariantsGenerator;
use crate::query_compiler::QueryGraph;
use cosmolkit as ck;
use pyo3::prelude::*;

crate::configuration::type_projection! {
    #[pyclass(module = "cosmolkit", frozen, from_py_object, eq)]
    #[derive(Clone, PartialEq)]
/// Morgan atom-invariant selection: connectivity, standard features, or supplied feature query patterns.
pub struct MorganInvariants {
        pub(crate) inner: ck::MorganInvariants,
    }
}

#[pymethods]
impl MorganInvariants {
    #[classattr]
    #[pyo3(name = "Connectivity")]
    const CONNECTIVITY: Self = Self {
        inner: ck::MorganInvariants::Connectivity,
    };
    #[classattr]
    #[pyo3(name = "Features")]
    const FEATURES: Self = Self {
        inner: ck::MorganInvariants::Features,
    };
    #[staticmethod]
    #[pyo3(name = "FeaturePatterns")]
    /// Use the supplied query patterns to define atom-feature invariants.
    fn feature_patterns(py: Python<'_>, patterns: Vec<Py<QueryGraph>>) -> Self {
        Self {
            inner: ck::MorganInvariants::FeaturePatterns(
                patterns
                    .iter()
                    .map(|value| value.borrow(py).inner().copy_stored_state())
                    .collect(),
            ),
        }
    }
}

#[pyclass(module = "cosmolkit", frozen)]
/// Reusable atom-invariant provider for Morgan fingerprints.
pub struct MorganAtomInvariantsGenerator {
    pub(crate) inner: ck::MorganAtomInvariantsGenerator,
}
crate::representation::native_repr!(MorganAtomInvariantsGenerator, inner);

#[pymethods]
impl MorganAtomInvariantsGenerator {
    #[staticmethod]
    #[pyo3(signature=(include_ring_membership=true))]
    /// Create a connectivity-invariant provider, optionally including ring membership.
    fn connectivity(include_ring_membership: bool) -> Self {
        Self {
            inner: ck::MorganAtomInvariantsGenerator::connectivity(include_ring_membership),
        }
    }
    #[staticmethod]
    #[pyo3(signature=(patterns=None))]
    /// Create a feature-invariant provider; None selects the native feature patterns.
    fn features(py: Python<'_>, patterns: Option<Vec<Py<QueryGraph>>>) -> Self {
        Self {
            inner: ck::MorganAtomInvariantsGenerator::features(patterns.map(|values| {
                values
                    .iter()
                    .map(|value| value.borrow(py).inner().copy_stored_state())
                    .collect()
            })),
        }
    }
    #[staticmethod]
    /// Create a Morgan atom provider from an independent copy of the atom-pair invariant configuration.
    fn atom_pair(py: Python<'_>, generator: &AtomPairAtomInvariantsGenerator) -> PyResult<Self> {
        Ok(Self {
            inner: ck::MorganAtomInvariantsGenerator::atom_pair(generator.to_rust(py)?),
        })
    }
}

ck::project_configuration!(ck::MorganFingerprintParams);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_providers_capture_exact_graphs_and_configuration() {
        Python::initialize();
        Python::attach(|py| -> PyResult<()> {
            for patterns in [
                None,
                Some(vec![]),
                Some(vec![ck::parse_smarts("[#6]").unwrap()]),
            ] {
                let expected = ck::MorganAtomInvariantsGenerator::features(patterns.clone());
                let values = patterns
                    .clone()
                    .map(|values| {
                        values
                            .into_iter()
                            .map(|value| Py::new(py, QueryGraph::from_rust(value)))
                            .collect::<PyResult<Vec<_>>>()
                    })
                    .transpose()?;
                let actual = MorganAtomInvariantsGenerator::features(py, values);
                let expected =
                    ck::MorganFingerprintGenerator::new(None, Some(&expected), None).unwrap();
                let actual =
                    ck::MorganFingerprintGenerator::new(None, Some(&actual.inner), None).unwrap();
                assert_eq!(actual.to_json().unwrap(), expected.to_json().unwrap());
            }
            for include_rings in [false, true] {
                let actual = MorganAtomInvariantsGenerator::connectivity(include_rings);
                let expected = ck::MorganAtomInvariantsGenerator::connectivity(include_rings);
                let actual =
                    ck::MorganFingerprintGenerator::new(None, Some(&actual.inner), None).unwrap();
                let expected =
                    ck::MorganFingerprintGenerator::new(None, Some(&expected), None).unwrap();
                assert_eq!(actual.to_json().unwrap(), expected.to_json().unwrap());
            }
            let invariants = MorganInvariants::feature_patterns(
                py,
                vec![Py::new(
                    py,
                    QueryGraph::from_rust(ck::parse_smarts("O").unwrap()),
                )?],
            );
            let mut native = ck::MorganFingerprintParams::default();
            native.from_atoms = Some(vec![]);
            native.custom_atom_invariants = Some(vec![u32::MAX]);
            native.invariants = invariants.inner.clone();
            let params = MorganFingerprintParams::from_rust(py, native)?;
            let params = params.to_rust(py)?;
            assert_eq!(params.from_atoms, Some(vec![]));
            assert_eq!(params.ignore_atoms, None);
            assert_eq!(params.custom_atom_invariants, Some(vec![u32::MAX]));
            assert_eq!(params.invariants, invariants.inner);
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn python_morgan_configuration_handoffs_preserve_recursive_stored_state() {
        use ck::{
            Atom, AtomId, AtomQueryPredicate, AtomSpec, Element, PropertyValue, QueryAtom,
            QueryNode, RecursiveStructureQuery,
        };
        use pyo3::types::PyDict;

        let mut carrier = Atom::from_spec(AtomId::new(0), AtomSpec::new(Element::C));
        carrier.set_temporary_flags(u64::MAX);
        carrier
            .set_prop(
                ck::PropertyText::from_bytes(b"z\xff"),
                PropertyValue::String(ck::PropertyText::from_bytes(b"v\0")),
            )
            .unwrap();
        let atom =
            QueryAtom::from_carrier_parts(carrier, QueryNode::Predicate(AtomQueryPredicate::Any));
        let conformer = ck::Conformer2D::new(8, vec![[-0.0, 2.0]]).with_prop(
            ck::PropertyText::from_bytes(b"k\xff"),
            ck::PropertyText::from_bytes(b"v\xff"),
        );
        let stereo = ck::StereoGroup::new(ck::StereoGroupKind::Or, vec![AtomId::new(0)], vec![])
            .unwrap()
            .with_id(7)
            .with_write_id(9);
        let mut inner = ck::QueryGraph::from_parts(
            vec![atom],
            vec![],
            vec![(
                ck::PropertyText::from_bytes(b"q\xff"),
                PropertyValue::Int(23),
            )],
            vec![conformer],
            vec![],
            vec![stereo],
        )
        .unwrap();
        inner
            .set_source_conformer_order(Some(vec![ck::CoordinateDimension::TwoD]))
            .unwrap();
        ck::replace_query_substance_groups(
            &mut inner,
            vec![
                ck::SubstanceGroup::new(
                    ck::SubstanceGroupId::new(0),
                    ck::SubstanceGroupKind::Generic(ck::PropertyText::from_bytes(b"\xff")),
                )
                .with_atoms(vec![AtomId::new(0)]),
            ],
        )
        .unwrap();
        let decomposition = ck::model::ring_decomposition::RingDecomposition::new(
            ck::model::ring_decomposition::RingGraph {
                node_count: 0,
                adjacency: vec![],
                edges: vec![],
                edge_ids_by_endpoints: Default::default(),
            },
            vec![],
            1.0,
            vec![],
        )
        .unwrap();
        inner.replace_source_ring_info(ck::SourceRingInfo {
            initialized: true,
            find_type: 2,
            atom_members: vec![vec![0]],
            atom_rings: vec![vec![AtomId::new(0)]],
            relevant_cycle_count: Some(7),
            decomposition: Some(std::sync::Arc::new(decomposition)),
            fused_rings: vec![vec![true]],
            num_fused_bonds: vec![1],
            ..Default::default()
        });
        let mut nested = RecursiveStructureQuery::from_query_graph(inner, 17)
            .with_source_smarts(ck::PropertyText::from_bytes(b"\xff\0"));
        nested.insert_atom_index(-4);
        let atom = QueryAtom::from_parts(
            Atom::from_spec(AtomId::new(0), AtomSpec::new(Element::C)),
            QueryNode::Predicate(AtomQueryPredicate::RecursiveSmarts(nested)),
        );
        let graph = ck::QueryGraph::from_parts(
            vec![atom],
            vec![],
            Vec::<(ck::PropertyText, PropertyValue)>::new(),
            vec![],
            vec![],
            vec![],
        )
        .unwrap();
        let expected_graph = graph.copy_stored_state();
        let original = ck::FingerprintConfig::morgan(ck::MorganFingerprintParams {
            invariants: ck::MorganInvariants::FeaturePatterns(vec![graph.copy_stored_state()]),
            ..Default::default()
        });
        let expected = ck::FingerprintBatch::from_fingerprints(&[], &original)
            .unwrap()
            .metadata()
            .unwrap()
            .to_dict();

        Python::initialize();
        Python::attach(|py| -> PyResult<()> {
            let graph = Py::new(py, QueryGraph::from_rust(graph))?;
            let invariants = py
                .get_type::<MorganInvariants>()
                .call_method1("FeaturePatterns", (vec![graph],))?;
            let kwargs = PyDict::new(py);
            kwargs.set_item("invariants", &invariants)?;
            let params = py
                .get_type::<MorganFingerprintParams>()
                .call((), Some(&kwargs))?;
            let getter = params.getattr("invariants")?;
            let kwargs_again = PyDict::new(py);
            kwargs_again.set_item("invariants", getter)?;
            let params_again = py
                .get_type::<MorganFingerprintParams>()
                .call((), Some(&kwargs_again))?;
            for params in [&params, &params_again] {
                let params = params
                    .extract::<PyRef<'_, MorganFingerprintParams>>()?
                    .to_rust(py)?;
                let ck::MorganInvariants::FeaturePatterns(patterns) = &params.invariants else {
                    panic!("feature patterns")
                };
                assert_eq!(&patterns[0], &expected_graph);
                let QueryNode::Predicate(AtomQueryPredicate::RecursiveSmarts(recursive)) =
                    patterns[0].atoms()[0].predicate()
                else {
                    panic!("recursive query")
                };
                assert_eq!(recursive.source_smarts().unwrap().as_bytes(), b"\xff\0");
                assert_eq!(
                    recursive.atom_indices().iter().copied().collect::<Vec<_>>(),
                    vec![-4]
                );
                let nested = recursive.query_graph().unwrap();
                assert_eq!(nested.atoms()[0].temporary_flags(), u64::MAX);
                assert_eq!(
                    nested.conformers_2d()[0].coordinates()[0][0].to_bits(),
                    (-0.0f64).to_bits()
                );
                assert_eq!(nested.stereo_groups()[0].write_id(), 9);
                assert!(nested.source_ring_info().decomposition.is_some());
                let config = ck::FingerprintConfig::morgan(params);
                let batch = ck::FingerprintBatch::from_fingerprints(&[], &config).unwrap();
                assert_eq!(batch.metadata().unwrap().to_dict(), expected);
                assert_eq!(batch.clone().metadata().unwrap().to_dict(), expected);
            }
            Ok(())
        })
        .unwrap();
    }
}
