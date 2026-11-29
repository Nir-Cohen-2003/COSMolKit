//! Native fingerprint preparation and bounded NumPy tile transport.
use crate::canonical_fingerprint_values::MorganFingerprintParams;
use crate::canonical_topological::TopologicalFingerprintParams;
use crate::canonical_values::{Fingerprint, SmilesParseParams};
use ::cosmolkit as ck;
use numpy::{PyArray2, PyArrayDescrMethods, PyArrayMethods, PyUntypedArrayMethods};
use pyo3::{
    exceptions::{PyTypeError, PyValueError},
    prelude::*,
    types::PyDict,
};
#[cfg(feature = "stubgen")]
use pyo3_stub_gen::derive::{
    gen_stub_pyclass, gen_stub_pyclass_enum, gen_stub_pyfunction, gen_stub_pymethods,
};

pyo3::create_exception!(cosmolkit, BulkSimilarityError, PyValueError);

#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FingerprintFamily {
    Morgan,
    Topological,
}
impl From<ck::FingerprintFamily> for FingerprintFamily {
    fn from(value: ck::FingerprintFamily) -> Self {
        match value {
            ck::FingerprintFamily::Morgan => Self::Morgan,
            ck::FingerprintFamily::Topological => Self::Topological,
        }
    }
}
#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FingerprintInputStage {
    Parse,
    Fingerprint,
    MissingFingerprint,
}
impl From<ck::FingerprintInputStage> for FingerprintInputStage {
    fn from(value: ck::FingerprintInputStage) -> Self {
        match value {
            ck::FingerprintInputStage::Parse => Self::Parse,
            ck::FingerprintInputStage::Fingerprint => Self::Fingerprint,
            ck::FingerprintInputStage::MissingFingerprint => Self::MissingFingerprint,
        }
    }
}
#[cfg_attr(feature = "stubgen", gen_stub_pyclass_enum)]
#[pyclass(module = "cosmolkit", frozen, eq, eq_int, skip_from_py_object)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FingerprintBatchOrigin {
    Generated,
    CallerDeclared,
}
impl From<ck::FingerprintBatchOrigin> for FingerprintBatchOrigin {
    fn from(value: ck::FingerprintBatchOrigin) -> Self {
        match value {
            ck::FingerprintBatchOrigin::Generated => Self::Generated,
            ck::FingerprintBatchOrigin::CallerDeclared => Self::CallerDeclared,
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct FingerprintConfig {
    inner: ck::FingerprintConfig,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl FingerprintConfig {
    #[staticmethod]
    fn morgan(params: &MorganFingerprintParams) -> Self {
        Self {
            inner: ck::FingerprintConfig::morgan(params.inner.clone()),
        }
    }
    #[staticmethod]
    fn topological(params: &TopologicalFingerprintParams) -> Self {
        Self {
            inner: ck::FingerprintConfig::topological(params.inner.clone()),
        }
    }
    #[getter]
    fn family(&self) -> FingerprintFamily {
        self.inner.family().into()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct BulkSimilarityParams {
    inner: ck::BulkSimilarityParams,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[pymethods]
impl BulkSimilarityParams {
    #[new]
    #[pyo3(signature = (*, batch_size=256, tile_rows=256, tile_cols=1024, n_jobs=None, progress_bar=false))]
    fn new(
        batch_size: usize,
        tile_rows: usize,
        tile_cols: usize,
        n_jobs: Option<usize>,
        progress_bar: bool,
    ) -> Self {
        Self {
            inner: ck::BulkSimilarityParams {
                batch_size,
                tile_rows,
                tile_cols,
                n_jobs,
                progress_bar,
            },
        }
    }
    #[getter]
    fn batch_size(&self) -> usize {
        self.inner.batch_size
    }
    #[getter]
    fn tile_rows(&self) -> usize {
        self.inner.tile_rows
    }
    #[getter]
    fn tile_cols(&self) -> usize {
        self.inner.tile_cols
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
pub(crate) struct FingerprintInputFailure {
    inner: ck::FingerprintInputFailure,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pymethods]
impl FingerprintInputFailure {
    #[getter]
    fn index(&self) -> usize {
        self.inner.index()
    }
    #[getter]
    fn stage(&self) -> FingerprintInputStage {
        self.inner.stage().into()
    }
    #[getter]
    fn input(&self) -> Option<String> {
        self.inner.input().map(str::to_owned)
    }
    #[getter]
    fn family(&self) -> FingerprintFamily {
        self.inner.family().into()
    }
    #[getter]
    #[gen_stub(override_return_type(
        type_repr = "SmilesError | MorganReadError | TopologicalFingerprintError | None"
    ))]
    fn cause(&self, py: Python<'_>) -> Option<Py<PyAny>> {
        let error = match self.inner.cause() {
            ck::FingerprintInputCause::Parse(error) => {
                crate::canonical_values::smiles_pyerr(py, error.as_ref())
            }
            ck::FingerprintInputCause::Morgan(error) => {
                crate::canonical_values::morgan_pyerr(py, error.as_ref())
            }
            ck::FingerprintInputCause::Topological(error) => {
                crate::canonical_topological::topological_pyerr(py, error.as_ref())
            }
            ck::FingerprintInputCause::MissingFingerprint => return None,
        };
        Some(error.value(py).clone().into_any().unbind())
    }
}

fn json_object(py: Python<'_>, value: &serde_json::Value) -> PyResult<Py<PyAny>> {
    let text =
        serde_json::to_string(value).map_err(|error| PyValueError::new_err(error.to_string()))?;
    Ok(py
        .import("json")?
        .getattr("loads")?
        .call1((text,))?
        .unbind())
}
#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct FingerprintBatchMetadata {
    inner: ck::FingerprintBatchMetadata,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pymethods]
impl FingerprintBatchMetadata {
    #[getter]
    fn family(&self) -> FingerprintFamily {
        self.inner.family().into()
    }
    #[getter]
    fn parser(&self) -> Option<SmilesParseParams> {
        self.inner
            .parser()
            .cloned()
            .map(|inner| SmilesParseParams { inner })
    }
    #[getter]
    fn origin(&self) -> FingerprintBatchOrigin {
        self.inner.origin().into()
    }
    #[getter]
    fn actual_widths(&self) -> Vec<Option<u32>> {
        self.inner.actual_widths().to_vec()
    }
    #[getter]
    #[gen_stub(override_return_type(type_repr="dict[str, typing.Any]", imports=("typing")))]
    fn configuration(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        json_object(py, self.inner.configuration())
    }
    #[gen_stub(override_return_type(type_repr="dict[str, typing.Any]", imports=("typing")))]
    fn to_dict(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        json_object(py, &self.inner.to_dict())
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct FingerprintBatch {
    inner: ck::FingerprintBatch,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pymethods]
impl FingerprintBatch {
    #[staticmethod]
    #[pyo3(signature=(smiles, *, config, parse_params=None, execution=None))]
    fn from_smiles(
        py: Python<'_>,
        #[gen_stub(override_type(type_repr="typing.Sequence[str]", imports=("typing")))]
        smiles: Vec<String>,
        config: &FingerprintConfig,
        parse_params: Option<&SmilesParseParams>,
        execution: Option<&BulkSimilarityParams>,
    ) -> PyResult<Self> {
        let parser =
            parse_params.map_or_else(ck::SmilesParseParams::default, |value| value.inner.clone());
        let execution = execution.map_or_else(ck::BulkSimilarityParams::default, |value| {
            value.inner.clone()
        });
        py.detach(|| ck::FingerprintBatch::from_smiles(&smiles, &config.inner, &parser, &execution))
            .map(|inner| Self { inner })
            .map_err(|error| bulk_pyerr(py, error))
    }
    #[staticmethod]
    #[pyo3(signature=(fingerprints, *, config))]
    fn from_fingerprints(
        py: Python<'_>,
        #[gen_stub(override_type(type_repr="typing.Sequence[Fingerprint | None]", imports=("typing")))]
        fingerprints: Vec<Option<Py<Fingerprint>>>,
        config: &FingerprintConfig,
    ) -> PyResult<Self> {
        let values = fingerprints
            .iter()
            .map(|value| value.as_ref().map(|value| value.borrow(py).inner.clone()))
            .collect::<Vec<_>>();
        ck::FingerprintBatch::from_fingerprints(&values, &config.inner)
            .map(|inner| Self { inner })
            .map_err(|error| bulk_pyerr(py, error))
    }
    #[getter]
    fn fingerprints(&self) -> Vec<Option<Fingerprint>> {
        self.inner
            .fingerprints()
            .iter()
            .map(|value| value.clone().map(|inner| Fingerprint { inner }))
            .collect()
    }
    #[getter]
    fn valid_mask(&self) -> Vec<bool> {
        self.inner.valid_mask()
    }
    #[getter]
    fn errors(&self) -> Vec<FingerprintInputFailure> {
        self.inner
            .errors()
            .iter()
            .cloned()
            .map(|inner| FingerprintInputFailure { inner })
            .collect()
    }
    #[getter]
    fn metadata(&self) -> FingerprintBatchMetadata {
        FingerprintBatchMetadata {
            inner: self.inner.metadata().clone(),
        }
    }
    fn __len__(&self) -> usize {
        self.inner.len()
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyclass)]
#[pyclass(module = "cosmolkit", frozen)]
pub(crate) struct BulkSimilarityResult {
    scores: Py<PyAny>,
    summary: ck::BulkSimilaritySummary,
}
#[cfg_attr(feature = "stubgen", gen_stub_pymethods)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pymethods]
impl BulkSimilarityResult {
    #[getter]
    #[gen_stub(override_return_type(type_repr="numpy.ndarray", imports=("numpy")))]
    fn scores(&self, py: Python<'_>) -> Py<PyAny> {
        self.scores.clone_ref(py)
    }
    #[getter]
    fn shape(&self) -> (usize, usize) {
        self.summary.shape()
    }
    #[getter]
    fn row_mask(&self) -> Vec<bool> {
        self.summary.row_mask().to_vec()
    }
    #[getter]
    fn column_mask(&self) -> Vec<bool> {
        self.summary.column_mask().to_vec()
    }
    #[getter]
    fn left_errors(&self) -> Vec<FingerprintInputFailure> {
        self.summary
            .left_errors()
            .iter()
            .cloned()
            .map(|inner| FingerprintInputFailure { inner })
            .collect()
    }
    #[getter]
    fn right_errors(&self) -> Vec<FingerprintInputFailure> {
        self.summary
            .right_errors()
            .iter()
            .cloned()
            .map(|inner| FingerprintInputFailure { inner })
            .collect()
    }
    #[getter]
    fn left_metadata(&self) -> FingerprintBatchMetadata {
        FingerprintBatchMetadata {
            inner: self.summary.left_metadata().clone(),
        }
    }
    #[getter]
    fn right_metadata(&self) -> FingerprintBatchMetadata {
        FingerprintBatchMetadata {
            inner: self.summary.right_metadata().clone(),
        }
    }
    #[getter]
    fn execution(&self) -> BulkSimilarityParams {
        BulkSimilarityParams {
            inner: self.summary.execution().clone(),
        }
    }
    #[getter]
    fn effective_n_jobs(&self) -> usize {
        self.summary.effective_n_jobs()
    }
    #[getter]
    fn effective_width(&self) -> Option<u32> {
        self.summary.effective_width()
    }
    #[getter]
    fn completed_tiles(&self) -> usize {
        self.summary.completed_tiles()
    }
    #[getter]
    fn dtype(&self) -> &'static str {
        self.summary.dtype()
    }
    #[getter]
    fn layout(&self) -> &'static str {
        self.summary.layout()
    }
    #[getter]
    fn invalid_value(&self) -> &'static str {
        self.summary.invalid_value()
    }
}

fn bulk_error_kind(source: &ck::BulkSimilarityError) -> &'static str {
    use ck::BulkSimilarityError as E;
    match source {
        E::InvalidParameter { .. } => "invalid_parameter",
        E::MorganConfig(_) => "morgan_config",
        E::TopologicalConfig(_) => "topological_config",
        E::Execution(_) => "execution",
        E::IncompatibleConfigurations => "incompatible_configurations",
        E::IncompatibleWidths { .. } => "incompatible_widths",
        E::SizeOverflow => "size_overflow",
        E::Allocation => "allocation",
        E::OutputAborted { .. } => "output_aborted",
        E::OutputFailure { source, .. } => bulk_error_kind(source),
        E::Fingerprint(_) => "fingerprint",
    }
}

fn bulk_pyerr(py: Python<'_>, source: ck::BulkSimilarityError) -> PyErr {
    use ck::BulkSimilarityError as E;
    let err = BulkSimilarityError::new_err(source.to_string());
    let result = (|| -> PyResult<()> {
        let value = err.value(py);
        value.setattr("domain", "bulk_similarity")?;
        let kind = bulk_error_kind(&source);
        value.setattr("kind", kind)?;
        match &source {
            E::InvalidParameter { name } => value.setattr("parameter", name)?,
            E::IncompatibleWidths {
                side,
                index,
                expected,
                actual,
            } => {
                value.setattr("side", side)?;
                value.setattr("index", index)?;
                value.setattr("expected", expected)?;
                value.setattr("actual", actual)?;
            }
            E::OutputAborted { completed_tiles }
            | E::OutputFailure {
                completed_tiles, ..
            } => value.setattr("completed_tiles", completed_tiles)?,
            _ => {}
        }
        Ok(())
    })();
    if let Err(error) = result {
        return error;
    }
    use std::error::Error;
    let cause = match source {
        E::OutputFailure { source, .. } => Some(bulk_pyerr(py, *source)),
        other => other
            .source()
            .map(|cause| crate::canonical_values::source_pyerr(py, cause)),
    };
    err.set_cause(py, cause);
    err
}

fn validate_output<'py>(
    py: Python<'py>,
    object: &Bound<'py, PyAny>,
    shape: (usize, usize),
) -> PyResult<()> {
    let array = object
        .cast::<PyArray2<f32>>()
        .map_err(|_| PyTypeError::new_err("out must be a two-dimensional float32 ndarray"))?;
    if array.shape() != [shape.0, shape.1] {
        return Err(PyValueError::new_err(
            "out shape does not match similarity shape",
        ));
    }
    if array.dtype().is_native_byteorder() != Some(true) {
        return Err(PyValueError::new_err("out must use native byte order"));
    }
    if !array.is_c_contiguous() || array.strides().iter().any(|stride| *stride < 0) {
        return Err(PyValueError::new_err(
            "out must be C-contiguous with nonnegative strides",
        ));
    }
    if !array.is_aligned() {
        return Err(PyValueError::new_err("out must be aligned"));
    }
    if !object
        .getattr("flags")?
        .getattr("writeable")?
        .extract::<bool>()?
    {
        return Err(PyValueError::new_err("out must be writable"));
    }
    shape
        .0
        .checked_mul(shape.1)
        .and_then(|n| n.checked_mul(std::mem::size_of::<f32>()))
        .ok_or_else(|| PyValueError::new_err("out size overflow"))?;
    let borrow = array
        .try_readwrite()
        .map_err(|error| PyValueError::new_err(error.to_string()))?;
    drop(borrow);
    let _ = py;
    Ok(())
}

fn destination(
    py: Python<'_>,
    out: Option<&Bound<'_, PyAny>>,
    shape: (usize, usize),
) -> PyResult<Py<PyAny>> {
    let value = match out {
        Some(value) => value.clone().unbind(),
        None => {
            let kwargs = PyDict::new(py);
            kwargs.set_item("dtype", "float32")?;
            kwargs.set_item("order", "C")?;
            py.import("numpy")?
                .getattr("empty")?
                .call((shape,), Some(&kwargs))?
                .unbind()
        }
    };
    validate_output(py, value.bind(py), shape)?;
    Ok(value)
}

fn copy_tile(
    py: Python<'_>,
    owner: &Py<PyAny>,
    shape: (usize, usize),
    tile: &ck::SimilarityTile,
) -> PyResult<()> {
    py.check_signals()?;
    let object = owner.bind(py);
    validate_output(py, object, shape)?;
    let array = object
        .cast::<PyArray2<f32>>()
        .map_err(|_| PyTypeError::new_err("out no longer has float32 matrix type"))?;
    let mut borrow = array
        .try_readwrite()
        .map_err(|error| PyValueError::new_err(error.to_string()))?;
    let output = borrow
        .as_slice_mut()
        .map_err(|error| PyValueError::new_err(error.to_string()))?;
    for local_row in 0..tile.rows() {
        let start = tile
            .row_offset()
            .checked_add(local_row)
            .and_then(|row| row.checked_mul(shape.1))
            .and_then(|offset| offset.checked_add(tile.column_offset()))
            .ok_or_else(|| PyValueError::new_err("tile offset overflow"))?;
        let end = start
            .checked_add(tile.columns())
            .ok_or_else(|| PyValueError::new_err("tile offset overflow"))?;
        let source_start = local_row
            .checked_mul(tile.columns())
            .ok_or_else(|| PyValueError::new_err("tile offset overflow"))?;
        let source_end = source_start
            .checked_add(tile.columns())
            .ok_or_else(|| PyValueError::new_err("tile offset overflow"))?;
        let target = output
            .get_mut(start..end)
            .ok_or_else(|| PyValueError::new_err("tile exceeds out"))?;
        let source = tile
            .values()
            .get(source_start..source_end)
            .ok_or_else(|| PyValueError::new_err("tile payload is invalid"))?;
        target.copy_from_slice(source);
    }
    Ok(())
}

fn finish_output(
    py: Python<'_>,
    owner: Py<PyAny>,
    result: Result<ck::BulkSimilaritySummary, ck::BulkSimilarityError>,
    sink_error: Option<PyErr>,
) -> PyResult<BulkSimilarityResult> {
    match result {
        Ok(summary) => Ok(BulkSimilarityResult {
            scores: owner,
            summary,
        }),
        Err(error) => {
            if let Some(original) = sink_error {
                let completed = match &error {
                    ck::BulkSimilarityError::OutputFailure {
                        completed_tiles, ..
                    } => *completed_tiles,
                    _ => 0,
                };
                if let Err(context_error) = original.value(py).setattr("completed_tiles", completed)
                {
                    original.set_cause(py, Some(context_error));
                }
                Err(original)
            } else {
                Err(bulk_pyerr(py, error))
            }
        }
    }
}

#[cfg_attr(feature = "stubgen", gen_stub_pyfunction)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pyfunction]
#[pyo3(signature=(left, right, *, params=None, out=None))]
fn cross_similarity(
    py: Python<'_>,
    left: &FingerprintBatch,
    right: &FingerprintBatch,
    params: Option<&BulkSimilarityParams>,
    #[gen_stub(override_type(type_repr="numpy.ndarray | None", imports=("numpy")))] out: Option<
        &Bound<'_, PyAny>,
    >,
) -> PyResult<BulkSimilarityResult> {
    let shape = (left.inner.len(), right.inner.len());
    let owner = destination(py, out, shape)?;
    let params = params.map_or_else(ck::BulkSimilarityParams::default, |value| {
        value.inner.clone()
    });
    let (result, sink_error) = py.detach(|| {
        let mut sink_error = None;
        let mut sink = |tile: &ck::SimilarityTile| match Python::attach(|py| {
            copy_tile(py, &owner, shape, tile)
        }) {
            Ok(()) => Ok(()),
            Err(error) => {
                sink_error = Some(error);
                Err(ck::BulkSimilarityError::OutputAborted { completed_tiles: 0 })
            }
        };
        let result = ck::cross_similarity(&left.inner, &right.inner, &params, &mut sink);
        (result, sink_error)
    });
    finish_output(py, owner, result, sink_error)
}

#[cfg_attr(feature = "stubgen", gen_stub_pyfunction)]
#[cfg_attr(not(feature = "stubgen"), pyo3_stub_gen_derive::remove_gen_stub)]
#[pyfunction]
#[pyo3(signature=(left_smiles, right_smiles, *, config, parse_params=None, params=None, out=None))]
fn cross_similarity_smiles(
    py: Python<'_>,
    #[gen_stub(override_type(type_repr="typing.Sequence[str]", imports=("typing")))]
    left_smiles: Vec<String>,
    #[gen_stub(override_type(type_repr="typing.Sequence[str]", imports=("typing")))]
    right_smiles: Vec<String>,
    config: &FingerprintConfig,
    parse_params: Option<&SmilesParseParams>,
    params: Option<&BulkSimilarityParams>,
    #[gen_stub(override_type(type_repr="numpy.ndarray | None", imports=("numpy")))] out: Option<
        &Bound<'_, PyAny>,
    >,
) -> PyResult<BulkSimilarityResult> {
    let shape = (left_smiles.len(), right_smiles.len());
    let owner = destination(py, out, shape)?;
    let parser =
        parse_params.map_or_else(ck::SmilesParseParams::default, |value| value.inner.clone());
    let params = params.map_or_else(ck::BulkSimilarityParams::default, |value| {
        value.inner.clone()
    });
    let (result, sink_error) = py.detach(|| {
        let mut sink_error = None;
        let mut sink = |tile: &ck::SimilarityTile| match Python::attach(|py| {
            copy_tile(py, &owner, shape, tile)
        }) {
            Ok(()) => Ok(()),
            Err(error) => {
                sink_error = Some(error);
                Err(ck::BulkSimilarityError::OutputAborted { completed_tiles: 0 })
            }
        };
        let result = ck::cross_similarity_smiles(
            &left_smiles,
            &right_smiles,
            &config.inner,
            &parser,
            &params,
            &mut sink,
        );
        (result, sink_error)
    });
    finish_output(py, owner, result, sink_error)
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add(
        "BulkSimilarityError",
        module.py().get_type::<BulkSimilarityError>(),
    )?;
    module.add_class::<FingerprintFamily>()?;
    module.add_class::<FingerprintInputStage>()?;
    module.add_class::<FingerprintBatchOrigin>()?;
    module.add_class::<FingerprintConfig>()?;
    module.add_class::<BulkSimilarityParams>()?;
    module.add_class::<FingerprintInputFailure>()?;
    module.add_class::<FingerprintBatchMetadata>()?;
    module.add_class::<FingerprintBatch>()?;
    module.add_class::<BulkSimilarityResult>()?;
    module.add_function(wrap_pyfunction!(cross_similarity, module)?)?;
    module.add_function(wrap_pyfunction!(cross_similarity_smiles, module)?)?;
    Ok(())
}

#[cfg(all(test, feature = "python-embed-tests"))]
mod output_transport_tests {
    use super::*;
    use pyo3::exceptions::PyKeyboardInterrupt;

    #[test]
    fn borrowed_output_conflict_and_interruption_preserve_original_exception_and_progress() {
        Python::initialize();
        Python::attach(|py| {
            let array = PyArray2::<f32>::zeros(py, [1, 1], false);
            let owner = array.as_any().clone().unbind();
            let _borrow = array.readonly();
            let config = ck::FingerprintConfig::morgan(ck::MorganFingerprintParams::default());
            let batch =
                ck::FingerprintBatch::from_fingerprints(&[Some(ck::Fingerprint::new(64))], &config)
                    .unwrap();
            let mut original = None;
            let result = ck::cross_similarity(
                &batch,
                &batch,
                &ck::BulkSimilarityParams::default(),
                &mut |tile| match copy_tile(py, &owner, (1, 1), tile) {
                    Ok(()) => Ok(()),
                    Err(error) => {
                        original = Some(error);
                        Err(ck::BulkSimilarityError::OutputAborted { completed_tiles: 0 })
                    }
                },
            );
            let original = original.expect("overlapping Rust NumPy borrow rejected");
            let identity = original.value(py).as_ptr();
            let returned = finish_output(py, owner, result, Some(original))
                .err()
                .unwrap();
            assert_eq!(returned.value(py).as_ptr(), identity);
            assert_eq!(
                returned
                    .value(py)
                    .getattr("completed_tiles")
                    .unwrap()
                    .extract::<usize>()
                    .unwrap(),
                0
            );
            let array = PyArray2::<f32>::zeros(py, [2, 2], false);
            array.call_method1("fill", (-7.0,)).unwrap();
            let owner = array.as_any().clone().unbind();
            let larger = ck::FingerprintBatch::from_fingerprints(
                &[
                    Some(ck::Fingerprint::new(64)),
                    Some(ck::Fingerprint::new(64)),
                ],
                &config,
            )
            .unwrap();
            let controls = ck::BulkSimilarityParams {
                tile_rows: 1,
                tile_cols: 1,
                ..Default::default()
            };
            let mut original = None;
            let mut calls = 0;
            let result = ck::cross_similarity(&larger, &larger, &controls, &mut |tile| {
                calls += 1;
                if calls == 2 {
                    original = Some(PyKeyboardInterrupt::new_err("interrupted"));
                    Err(ck::BulkSimilarityError::OutputAborted { completed_tiles: 0 })
                } else {
                    copy_tile(py, &owner, (2, 2), tile).unwrap();
                    Ok(())
                }
            });
            let original = original.unwrap();
            let identity = original.value(py).as_ptr();
            let returned = finish_output(py, owner, result, Some(original))
                .err()
                .unwrap();
            assert_eq!(returned.value(py).as_ptr(), identity);
            assert!(returned.is_instance_of::<PyKeyboardInterrupt>(py));
            assert_eq!(
                returned
                    .value(py)
                    .getattr("completed_tiles")
                    .unwrap()
                    .extract::<usize>()
                    .unwrap(),
                1
            );
            assert_eq!(
                array.readonly().as_slice().unwrap(),
                &[0.0, -7.0, -7.0, -7.0]
            );
        });
    }

    #[test]
    fn late_allocation_projection_preserves_kind_cause_and_progress() {
        Python::initialize();
        Python::attach(|py| {
            let error = bulk_pyerr(
                py,
                ck::BulkSimilarityError::OutputFailure {
                    completed_tiles: 3,
                    source: Box::new(ck::BulkSimilarityError::Allocation),
                },
            );
            assert_eq!(
                error
                    .value(py)
                    .getattr("kind")
                    .unwrap()
                    .extract::<String>()
                    .unwrap(),
                "allocation"
            );
            assert_eq!(
                error
                    .value(py)
                    .getattr("completed_tiles")
                    .unwrap()
                    .extract::<usize>()
                    .unwrap(),
                3
            );
            assert_eq!(
                error
                    .cause(py)
                    .unwrap()
                    .value(py)
                    .getattr("kind")
                    .unwrap()
                    .extract::<String>()
                    .unwrap(),
                "allocation"
            );
        });
    }
}
