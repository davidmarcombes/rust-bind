use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

/// Python wrapper that provides a Pythonic API for the Rust `Calculator`.
#[pyclass(module = "earth_py")]
struct Calculator {
    inner: nucleus::Calculator,
}

#[pymethods]
impl Calculator {
    /// Create a new, zeroed calculator.
    #[new]
    fn new() -> Self {
        Self {
            inner: nucleus::Calculator::new(),
        }
    }

    /// Add a value to the current total and return the new total.
    fn add(&mut self, value: f64) -> PyResult<f64> {
        self.inner
            .add(value)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }

    /// Add a value to the current total asynchronously.
    fn add_async(slf: Py<Self>, py: Python<'_>, value: f64) -> PyResult<Bound<'_, PyAny>> {
        let fut = async move {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            Python::with_gil(|py| {
                let mut s = slf.borrow_mut(py);
                s.inner
                    .add(value)
                    .map_err(|e| PyRuntimeError::new_err(e.to_string()))
            })
        };
        pyo3_async_runtimes::tokio::future_into_py(py, fut)
    }

    /// Multiply the current total by a value and return the new total.
    fn multiply(&mut self, value: f64) -> PyResult<f64> {
        self.inner
            .multiply(value)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }

    /// Reset the calculator to zero.
    fn reset(&mut self) {
        self.inner.reset()
    }

    /// The current total value.
    #[getter]
    fn value(&self) -> f64 {
        self.inner.get_value()
    }

    /// Serialize the current state to a JSON string.
    fn to_json(&self) -> PyResult<String> {
        self.inner
            .to_json()
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }

    /// Create a new calculator from a JSON string.
    #[staticmethod]
    fn from_json(s: &str) -> PyResult<Self> {
        let inner = nucleus::Calculator::from_json(s)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(Self { inner })
    }

    fn __repr__(&self) -> String {
        format!("Calculator(value={})", self.value())
    }
}

#[pymodule]
fn earth_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    pyo3_log::init();
    m.add_class::<Calculator>()?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
