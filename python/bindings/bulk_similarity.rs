//! Native fingerprint preparation and bounded NumPy tile transport.
use crate::batch_fingerprint_values::TopologicalFingerprintParams;
use crate::chemical_values::enum_value;
use crate::extension::SmilesParseParams;
use crate::fingerprint_batch::FingerprintBatch;
use crate::morgan_configuration::MorganFingerprintParams;
use crate::native::Fingerprint;
use ::cosmolkit as ck;
use numpy::{PyArray2, PyArrayDescrMethods, PyArrayMethods, PyUntypedArrayMethods};
use pyo3::BoundObject;
use pyo3::{
    exceptions::{PyTypeError, PyValueError},
    prelude::*,
    types::PyDict,
};

struct Float32Output<'py>(Bound<'py, PyAny>);
impl<'a, 'py> FromPyObject<'a, 'py> for Float32Output<'py> {
    type Error = PyErr;
    const INPUT_TYPE: pyo3::inspect::PyStaticExpr = pyo3::type_hint_identifier!("numpy", "ndarray");
    fn extract(value: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        Ok(Self(value.to_owned().into_bound()))
    }
}

enum_value!(FingerprintFamily, {
    Morgan,
    Topological,
});
enum_value!(FingerprintInputStage, {
    Parse,
    Fingerprint,
    MissingFingerprint,
});
enum_value!(FingerprintBatchOrigin, {
    Generated,
    CallerDeclared,
});

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Explicit Morgan or topological fingerprint configuration.
pub struct FingerprintConfig {
    inner: ck::FingerprintConfig,
}
}
#[pymethods]
impl FingerprintConfig {
    #[staticmethod]
    /// Create a configuration from Morgan fingerprint parameters.
    fn morgan(py: Python<'_>, params: &MorganFingerprintParams) -> PyResult<Self> {
        Ok(Self {
            inner: ck::FingerprintConfig::morgan(params.to_rust(py)?),
        })
    }
    #[staticmethod]
    /// Create a configuration from topological fingerprint parameters.
    fn topological(py: Python<'_>, params: &TopologicalFingerprintParams) -> PyResult<Self> {
        Ok(Self {
            inner: ck::FingerprintConfig::topological(params.to_rust(py)?),
        })
    }
    #[getter]
    /// Fingerprint algorithm family.
    fn family(&self) -> FingerprintFamily {
        self.inner.family().into()
    }
}

ck::project_configuration!(ck::BulkSimilarityParams);

crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Indexed failure while preparing an input fingerprint.
pub struct FingerprintInputFailure {
    inner: ck::FingerprintInputFailure,
}
}
#[pymethods]
impl FingerprintInputFailure {
    #[getter]
    /// Zero-based index of the input record.
    fn index(&self) -> usize {
        self.inner.index()
    }
    #[getter]
    /// Stage where the event or failure occurred.
    fn stage(&self) -> FingerprintInputStage {
        self.inner.stage().into()
    }
    #[getter]
    /// Original input text when available.
    fn input(&self) -> Option<String> {
        self.inner.input().map(str::to_owned)
    }
    #[getter]
    /// Fingerprint algorithm family.
    fn family(&self) -> FingerprintFamily {
        self.inner.family().into()
    }
    #[getter]
    #[doc = r#"{"role":"return_type","type":"SmilesError | MorganReadError | TopologicalFingerprintError | None"}"#]
    /// Typed native cause of the preparation failure, when present.
    fn cause(&self, py: Python<'_>) -> Option<Py<PyAny>> {
        let error = match self.inner.cause() {
            ck::FingerprintInputCause::Parse(error) => {
                crate::operation_errors::SmilesError::from_ref(
                    crate::io_source_errors::ErrorRef::new(error.clone()),
                )
            }
            ck::FingerprintInputCause::Morgan(error) => {
                crate::morgan_errors::MorganReadError::from_ref(
                    crate::io_source_errors::ErrorRef::new(error.clone()),
                )
            }
            ck::FingerprintInputCause::Topological(error) => {
                crate::topological_fingerprint_errors::TopologicalFingerprintError::from_ref(
                    crate::io_source_errors::ErrorRef::new(error.clone()),
                )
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
crate::configuration::type_projection! {
#[pyclass(module = "cosmolkit", frozen)]
/// Preparation provenance and actual fingerprint widths.
pub struct FingerprintBatchMetadata {
    inner: ck::FingerprintBatchMetadata,
}
}
#[pymethods]
impl FingerprintBatchMetadata {
    #[getter]
    /// Fingerprint algorithm family.
    fn family(&self) -> FingerprintFamily {
        self.inner.family().into()
    }
    #[getter]
    /// SMILES parser configuration, if the batch was parsed.
    fn parser(&self, py: Python<'_>) -> PyResult<Option<SmilesParseParams>> {
        self.inner
            .parser()
            .cloned()
            .map(|inner| SmilesParseParams::from_rust(py, inner))
            .transpose()
    }
    #[getter]
    /// Origin or declared provenance associated with this value.
    fn origin(&self) -> FingerprintBatchOrigin {
        self.inner.origin().into()
    }
    #[getter]
    /// Fingerprint widths in batch order; missing rows are None.
    fn actual_widths(&self) -> Vec<Option<u32>> {
        self.inner.actual_widths().to_vec()
    }
    #[getter]
    #[doc = r#"{"role":"return_type","type":"dict[str, object]"}"#]
    /// JSON-compatible fingerprint configuration and provenance.
    fn configuration(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        json_object(py, self.inner.configuration())
    }

    #[doc = r#"{"role":"return_type","type":"dict[str, object]"}"#]
    /// Return the complete JSON-compatible preparation metadata.
    fn to_dict(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        json_object(py, &self.inner.to_dict())
    }
}

#[pymethods]
impl FingerprintBatch {
    #[staticmethod]
    #[pyo3(signature=(smiles, *, config, parse_params=None, execution=None))]
    /// Prepare ordered fingerprints from SMILES and retain input failures.
    fn from_smiles(
        py: Python<'_>,

        smiles: Vec<String>,
        config: &FingerprintConfig,
        parse_params: Option<&SmilesParseParams>,
        execution: Option<&BulkSimilarityParams>,
    ) -> PyResult<Self> {
        let parser = parse_params
            .map(|value| value.to_rust(py))
            .transpose()?
            .unwrap_or_default();
        let execution = execution
            .map(|value| value.to_rust(py))
            .transpose()?
            .unwrap_or_default();
        py.detach(|| ck::FingerprintBatch::from_smiles(&smiles, &config.inner, &parser, &execution))
            .map(Self::from)
            .map_err(|error| bulk_pyerr(py, error))
    }
    #[staticmethod]
    #[pyo3(signature=(fingerprints, *, config))]
    /// Prepare ordered optional fingerprints with caller-declared configuration.
    fn from_fingerprints(
        py: Python<'_>,

        fingerprints: Vec<Option<Py<Fingerprint>>>,
        config: &FingerprintConfig,
    ) -> PyResult<Self> {
        let values = fingerprints
            .iter()
            .map(|value| value.as_ref().map(|value| value.borrow(py).inner.clone()))
            .collect::<Vec<_>>();
        ck::FingerprintBatch::from_fingerprints(&values, &config.inner)
            .map(Self::from)
            .map_err(|error| bulk_pyerr(py, error))
    }
    #[getter]
    /// Detached optional fingerprints in batch order.
    fn fingerprints(&self) -> Vec<Option<Fingerprint>> {
        self.inner
            .fingerprints()
            .iter()
            .map(|value| value.clone().map(|inner| Fingerprint { inner }))
            .collect()
    }
    #[getter]
    /// True for each successful input or valid fingerprint.
    fn valid_mask(&self) -> Vec<bool> {
        self.inner.valid_mask()
    }
    #[getter]
    /// Indexed failures encountered during preparation.
    fn errors(&self) -> Vec<FingerprintInputFailure> {
        self.inner
            .errors()
            .iter()
            .cloned()
            .map(|inner| FingerprintInputFailure { inner })
            .collect()
    }
    #[getter]
    /// Preparation metadata, or None for an unprepared batch.
    fn metadata(&self) -> Option<FingerprintBatchMetadata> {
        self.inner
            .metadata()
            .cloned()
            .map(|inner| FingerprintBatchMetadata { inner })
    }
}

#[pyclass(module = "cosmolkit", frozen)]
/// Rectangular similarity scores with masks, errors and execution metadata.
pub struct BulkSimilarityResult {
    scores: Py<PyAny>,
    summary: ck::BulkSimilaritySummary,
}
#[pymethods]
impl BulkSimilarityResult {
    fn __repr__(&self) -> String {
        format!(
            "BulkSimilarityResult(shape={:?}, completed_tiles={})",
            self.summary.shape(),
            self.summary.completed_tiles()
        )
    }
    #[getter]
    #[doc = r#"{"role":"return_type","imports":["numpy"],"type":"numpy.ndarray[tuple[int, int], numpy.dtype[numpy.float32]]"}"#]
    /// Float32 matrix of pairwise similarities.
    fn scores(&self, py: Python<'_>) -> Py<PyAny> {
        self.scores.clone_ref(py)
    }
    #[getter]
    /// Number of rows and columns in the score matrix.
    fn shape(&self) -> (usize, usize) {
        self.summary.shape()
    }
    #[getter]
    /// Validity mask for the left input.
    fn row_mask(&self) -> Vec<bool> {
        self.summary.row_mask().to_vec()
    }
    #[getter]
    /// Validity mask for the right input.
    fn column_mask(&self) -> Vec<bool> {
        self.summary.column_mask().to_vec()
    }
    #[getter]
    /// Indexed left-input preparation failures.
    fn left_errors(&self) -> Vec<FingerprintInputFailure> {
        self.summary
            .left_errors()
            .iter()
            .cloned()
            .map(|inner| FingerprintInputFailure { inner })
            .collect()
    }
    #[getter]
    /// Indexed right-input preparation failures.
    fn right_errors(&self) -> Vec<FingerprintInputFailure> {
        self.summary
            .right_errors()
            .iter()
            .cloned()
            .map(|inner| FingerprintInputFailure { inner })
            .collect()
    }
    #[getter]
    /// Preparation provenance for the left batch.
    fn left_metadata(&self) -> FingerprintBatchMetadata {
        FingerprintBatchMetadata {
            inner: self.summary.left_metadata().clone(),
        }
    }
    #[getter]
    /// Preparation provenance for the right batch.
    fn right_metadata(&self) -> FingerprintBatchMetadata {
        FingerprintBatchMetadata {
            inner: self.summary.right_metadata().clone(),
        }
    }
    #[getter]
    /// Effective execution parameters for this calculation.
    fn execution(&self, py: Python<'_>) -> PyResult<BulkSimilarityParams> {
        BulkSimilarityParams::from_rust(py, self.summary.execution().clone())
    }
    #[getter]
    /// Number of native workers used.
    fn effective_n_jobs(&self) -> usize {
        self.summary.effective_n_jobs()
    }
    #[getter]
    /// Common fingerprint width, if any valid fingerprints exist.
    fn effective_width(&self) -> Option<u32> {
        self.summary.effective_width()
    }
    #[getter]
    /// Number of tiles committed to the output.
    fn completed_tiles(&self) -> usize {
        self.summary.completed_tiles()
    }
    #[getter]
    /// Element type of the score matrix.
    fn dtype(&self) -> &'static str {
        self.summary.dtype()
    }
    #[getter]
    /// Storage layout of the score matrix.
    fn layout(&self) -> &'static str {
        self.summary.layout()
    }
    #[getter]
    /// Representation used for invalid rows and columns.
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
        E::MissingConfiguration { .. } => "missing_configuration",
        E::IncompatibleWidths { .. } => "incompatible_widths",
        E::SizeOverflow => "size_overflow",
        E::Allocation => "allocation",
        E::OutputAborted { .. } => "output_aborted",
        E::OutputFailure { source, .. } => bulk_error_kind(source),
        E::Fingerprint(_) => "fingerprint",
    }
}

type BulkErrorSource = crate::error_framework::Source<
    crate::error_framework::ErrorObject<crate::morgan_errors::MorganReadError>,
    crate::error_framework::Source<
        crate::error_framework::ErrorObject<
            crate::topological_fingerprint_errors::TopologicalFingerprintError,
        >,
        crate::error_framework::Source<
            crate::error_framework::ErrorObject<crate::batch_errors::BatchValidationError>,
            crate::error_framework::Source<
                crate::error_framework::ErrorObject<crate::errors::FingerprintError>,
                crate::error_framework::ErrorObject<BulkSimilarityError>,
            >,
        >,
    >,
>;
crate::error_framework::error_projection! {record
#[doc = r#"{"role":"error_record"}"#]
pub struct BulkSimilarityError { inner: crate::retained_error::RetainedError<ck::BulkSimilarityError> }
}
crate::error_framework::error_projection! {methods impl BulkSimilarityError {
    /// Native subsystem that reported this failure.
    #[getter] fn domain(&self) -> &'static str { "bulk_similarity" }
    /// Native category of this event, failure or disposition.
    #[getter] fn kind(&self) -> &'static str { bulk_error_kind(self.inner.as_ref()) }
    /// Name of the invalid parameter, when applicable.
    #[getter] fn parameter(&self) -> Option<&'static str> { match self.inner.as_ref() { ck::BulkSimilarityError::InvalidParameter { name } => Some(name), _ => None } }
    /// Input side associated with a configuration or width error.
    #[getter] fn side(&self) -> Option<&'static str> { match self.inner.as_ref() { ck::BulkSimilarityError::IncompatibleWidths { side, .. } | ck::BulkSimilarityError::MissingConfiguration { side } => Some(side), _ => None } }
    /// Zero-based index of the input record.
    #[getter] fn index(&self) -> Option<usize> { match self.inner.as_ref() { ck::BulkSimilarityError::IncompatibleWidths { index, .. } => Some(*index), _ => None } }
    /// Expected fingerprint width when widths differ.
    #[getter] fn expected(&self) -> Option<u32> { match self.inner.as_ref() { ck::BulkSimilarityError::IncompatibleWidths { expected, .. } => Some(*expected), _ => None } }
    /// Actual fingerprint width when widths differ.
    #[getter] fn actual(&self) -> Option<u32> { match self.inner.as_ref() { ck::BulkSimilarityError::IncompatibleWidths { actual, .. } => Some(*actual), _ => None } }
    /// Number of tiles committed to the output.
    #[getter] fn completed_tiles(&self) -> Option<usize> { match self.inner.as_ref() { ck::BulkSimilarityError::OutputAborted { completed_tiles } | ck::BulkSimilarityError::OutputFailure { completed_tiles, .. } => Some(*completed_tiles), _ => None } }
    #[staticmethod]
    #[doc = r#"{"role":"error_source"}"#]
    /// Underlying native failure, identical to the exception cause when present.
    fn source<'py>(slf: Bound<'py, pyo3::exceptions::PyBaseException>) -> PyResult<Option<BulkErrorSource>> {
        slf.getattr("__cause__")?.extract()
    }
    fn __str__(&self) -> String { self.inner.to_string() }
}}
fn bulk_pyerr(py: Python<'_>, source: ck::BulkSimilarityError) -> PyErr {
    bulk_pyerr_ref(
        py,
        crate::io_source_errors::ErrorRef::new(std::sync::Arc::new(source)),
    )
}
fn bulk_pyerr_ref(py: Python<'_>, node: crate::io_source_errors::ErrorRef) -> PyErr {
    let inner =
        crate::retained_error::RetainedError::<ck::BulkSimilarityError>::from_ref(node.clone());
    let cause = node.source().map(|source| match inner.as_ref() {
        ck::BulkSimilarityError::MorganConfig(_) => {
            crate::morgan_errors::MorganReadError::from_ref(source)
        }
        ck::BulkSimilarityError::TopologicalConfig(_) => {
            crate::topological_fingerprint_errors::TopologicalFingerprintError::from_ref(source)
        }
        ck::BulkSimilarityError::Execution(value) => {
            crate::batch_errors::BatchValidationError::from_rust(value.clone())
        }
        ck::BulkSimilarityError::Fingerprint(value) => {
            crate::errors::FingerprintError::from_rust(value.clone())
        }
        ck::BulkSimilarityError::OutputFailure { .. } => bulk_pyerr_ref(py, source),
        _ => unreachable!(),
    });
    match Py::new(py, BulkSimilarityError { inner }) {
        Ok(value) => {
            let error = crate::error_framework::from_payload(value);
            error.set_cause(py, cause);
            error
        }
        Err(error) => error,
    }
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

#[pyfunction]
#[pyo3(signature=(left, right, *, params=None, out=None))]
/// Calculate a rectangular similarity matrix from prepared batches.
pub fn cross_similarity(
    py: Python<'_>,
    left: &FingerprintBatch,
    right: &FingerprintBatch,
    params: Option<&BulkSimilarityParams>,

    out: Option<Float32Output<'_>>,
) -> PyResult<BulkSimilarityResult> {
    let shape = (left.inner.len(), right.inner.len());
    let owner = destination(py, out.as_ref().map(|value| &value.0), shape)?;
    let params = params
        .map(|value| value.to_rust(py))
        .transpose()?
        .unwrap_or_default();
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

#[pyfunction]
#[pyo3(signature=(left_smiles, right_smiles, *, config, parse_params=None, params=None, out=None))]
/// Prepare SMILES inputs and calculate their rectangular similarity matrix.
pub fn cross_similarity_smiles(
    py: Python<'_>,

    left_smiles: Vec<String>,

    right_smiles: Vec<String>,
    config: &FingerprintConfig,
    parse_params: Option<&SmilesParseParams>,
    params: Option<&BulkSimilarityParams>,

    out: Option<Float32Output<'_>>,
) -> PyResult<BulkSimilarityResult> {
    let shape = (left_smiles.len(), right_smiles.len());
    let owner = destination(py, out.as_ref().map(|value| &value.0), shape)?;
    let parser = parse_params
        .map(|value| value.to_rust(py))
        .transpose()?
        .unwrap_or_default();
    let params = params
        .map(|value| value.to_rust(py))
        .transpose()?
        .unwrap_or_default();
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

#[cfg(test)]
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
