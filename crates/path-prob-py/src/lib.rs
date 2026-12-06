use hmm_core::parsing::{HmmError, ModelParams, TraceFixture, load_fixture};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pyclass(get_all)]
#[derive(Clone)]
#[allow(non_snake_case)]
pub struct PyModelParams {
    pub K: usize,
    pub pi: Vec<f64>,
    pub A: Vec<Vec<f64>>,
    pub mu: Vec<f64>,
    pub tau: Vec<f64>,
}

impl From<ModelParams> for PyModelParams {
    fn from(m: ModelParams) -> Self {
        Self {
            K: m.K,
            pi: m.pi,
            A: m.A,
            mu: m.mu,
            tau: m.tau,
        }
    }
}

#[pyclass(get_all)]
#[derive(Clone)]
pub struct PyTraceFixture {
    pub model: PyModelParams,
    pub statepath: Vec<usize>,
    pub obs_path: Vec<f64>,
}

impl From<TraceFixture> for PyTraceFixture {
    fn from(f: TraceFixture) -> Self {
        Self {
            model: f.model.into(),
            statepath: f.statepath,
            obs_path: f.obs_path,
        }
    }
}

fn to_py_err(err: HmmError) -> PyErr {
    PyValueError::new_err(err.to_string())
}

#[pyfunction]
fn py_load_fixture(path: &str) -> PyResult<PyTraceFixture> {
    load_fixture(path)
        .map(PyTraceFixture::from)
        .map_err(to_py_err)
}

#[pymodule]
fn path_prob(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(py_load_fixture, m)?)?;
    m.add_class::<PyModelParams>()?;
    m.add_class::<PyTraceFixture>()?;
    Ok(())
}
