use pyo3::prelude::*;

/// A Python module implemented in Rust.
#[pymodule]
mod ninja {
    use either::Either;
    use ninja::{
        common::types::{self, ArmoryMetadata, FieldValue},
        manager::ShurikenManager,
    };
    use pyo3::{
        prelude::*,
        types::{PyList, PyTuple},
    };
    use pyo3_async_runtimes::tokio::future_into_py;
    use pythonize::{depythonize, pythonize};
    use std::{collections::HashMap, path::PathBuf, sync::Arc};
    use tokio::sync::RwLock;

    #[pyclass(eq, from_py_object)]
    #[derive(Clone, PartialEq)]
    pub enum ShurikenState {
        Running(),
        Idle(),
        Error(String),
    }

    impl From<types::ShurikenState> for ShurikenState {
        fn from(state: types::ShurikenState) -> Self {
            match state {
                types::ShurikenState::Running => ShurikenState::Running(),
                types::ShurikenState::Idle => ShurikenState::Idle(),
                types::ShurikenState::Error(err) => ShurikenState::Error(err),
            }
        }
    }

    #[pyclass]
    pub struct Manager {
        inner: Arc<RwLock<ShurikenManager>>,
    }

    #[pymethods]
    impl Manager {
        #[staticmethod]
        fn create(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
            future_into_py(py, async move {
                let manager = ShurikenManager::new()
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

                Python::attach(|py| {
                    Py::new(
                        py,
                        Manager {
                            inner: Arc::new(RwLock::new(manager)),
                        },
                    )
                })
            })
        }

        fn start<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .start(&name)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn stop<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .stop(&name)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn list<'py>(&self, py: Python<'py>, with_state: bool) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                let result = inner
                    .write()
                    .await
                    .list(with_state)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

                Python::attach(|py| -> PyResult<Py<PyAny>> {
                    match result {
                        Either::Left(vec) => {
                            let py_vec: Vec<(String, ShurikenState)> = vec
                                .into_iter()
                                .map(|(name, state)| (name, ShurikenState::from(state)))
                                .collect();

                            Ok(PyTuple::new(py, py_vec)?.into_any().unbind())
                        }
                        Either::Right(vec) => Ok(PyList::new(py, vec)?.into_any().unbind()),
                    }
                })
            })
        }

        fn install<'py>(&self, py: Python<'py>, path: String) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            let path = PathBuf::from(path); // owned, can cross .await
            future_into_py(py, async move {
                if !path.exists() {
                    return Err(pyo3::exceptions::PyFileNotFoundError::new_err(format!(
                        "Path '{}' does not exist",
                        path.display()
                    )));
                }
                inner
                    .write()
                    .await
                    .install(&path) // borrow it here, inside the future
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn remove<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .remove(&name)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn configure<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .configure(&name)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn save_config<'py>(
            &self,
            py: Python<'py>,
            name: String,
            data: HashMap<String, String>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                let data: HashMap<String, FieldValue> =
                    data.into_iter().map(|(k, v)| (k, v.into())).collect();
                inner
                    .write()
                    .await
                    .save_config(&name, data)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn lockpick<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .lockpick(&name)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn refresh<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .refresh()
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn get<'py>(&self, py: Python<'py>, name: String) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                let shuriken = inner
                    .write()
                    .await
                    .get(name)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

                Python::attach(|py| {
                    let py_shuriken = pythonize(py, &shuriken)?;
                    Ok(py_shuriken.into_any().unbind())
                })
            })
        }

        fn reset_engine<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .reset_engine()
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn forge<'py>(
            &self,
            py: Python<'py>,
            output: Option<PathBuf>,
            metadata: &Bound<'py, PyAny>,
            path: PathBuf,
        ) -> PyResult<Bound<'py, PyAny>> {
            let metadata: ArmoryMetadata = depythonize(&metadata)?;
            let inner = self.inner.clone();
            future_into_py(py, async move {
                inner
                    .write()
                    .await
                    .forge(metadata, path, output)
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
            })
        }

        fn registry_get_all_shurikens<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                let shurikens = inner.write().await.registry_get_all_shurikens().await;

                Python::attach(|py| {
                    let py_shurikens = pythonize(py, &shurikens)?;
                    Ok(py_shurikens.into_any().unbind())
                })
            })
        }

        fn registry_get_shuriken<'py>(
            &self,
            py: Python<'py>,
            name: String,
        ) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                let shuriken = inner.write().await.registry_get_shuriken(name).await;

                Python::attach(|py| {
                    let py_shuriken = pythonize(py, &shuriken)?;
                    Ok(py_shuriken.into_any().unbind())
                })
            })
        }

        fn get_projects<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            let inner = self.inner.clone();
            future_into_py(py, async move {
                let projects = inner
                    .write()
                    .await
                    .get_projects()
                    .await
                    .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

                Python::attach(|py| {
                    let py_projects = pythonize(py, &projects)?;
                    Ok(py_projects.into_any().unbind())
                })
            })
        }
    }
}
