//! `lienzo._native`: figures and charts drawn in Rust. The spec arrives as JSON (a figure built in
//! Python by `lienzo`, plotnine-style, or a gallery chart: `{"kind": "sankey", …}`); the data as
//! any Arrow table (`__arrow_c_stream__`: Polars, pandas with pyarrow, PyArrow) or as plain columns
//! (a dict of lists of numbers or text).

use std::collections::BTreeMap;
use std::path::Path;

use arrow::compute::concat_batches;
use lienzo::{Column, Data, Drawing};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3_arrow::PyRecordBatchReader;

fn error(e: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// An Arrow stream (one batch, or several joined) as lienzo's data.
fn from_arrow(reader: PyRecordBatchReader) -> PyResult<Data> {
    let reader = reader.into_reader().map_err(error)?;
    let schema = reader.schema();
    let batches = reader.collect::<Result<Vec<_>, _>>().map_err(error)?;
    Ok(Data::from(concat_batches(&schema, &batches).map_err(error)?))
}

/// Columns given as numbers or text.
#[derive(FromPyObject)]
enum PyColumn {
    Numbers(Vec<Option<f64>>),
    Text(Vec<Option<String>>),
}

fn from_columns(columns: BTreeMap<String, PyColumn>) -> PyResult<Data> {
    let columns = columns
        .into_iter()
        .map(|(name, c)| match c {
            PyColumn::Numbers(v) => (name, Column::F64(v.into_iter().map(|x| x.unwrap_or(f64::NAN)).collect())),
            PyColumn::Text(v) => (name, Column::Text(v.into_iter().map(Option::unwrap_or_default).collect())),
        })
        .collect();
    Data::from_columns(columns).map_err(error)
}

/// What a Python caller passes as data.
#[derive(FromPyObject)]
enum PyData {
    Arrow(PyRecordBatchReader),
    Columns(BTreeMap<String, PyColumn>),
}

impl PyData {
    fn data(self) -> PyResult<Data> {
        match self {
            Self::Arrow(r) => from_arrow(r),
            Self::Columns(c) => from_columns(c),
        }
    }
}

/// The figure or chart (JSON spec) drawn from `data`, as SVG.
#[pyfunction]
fn svg(py: Python<'_>, spec: &str, data: PyData) -> PyResult<String> {
    let spec = Drawing::from_json(spec).map_err(error)?;
    let data = data.data()?;
    py.detach(move || spec.svg(&data)).map_err(error)
}

/// The figure or chart drawn from `data` and written to `output` (.svg, .pdf or .png).
#[pyfunction]
fn save(py: Python<'_>, spec: &str, data: PyData, output: &str) -> PyResult<()> {
    let spec = Drawing::from_json(spec).map_err(error)?;
    let data = data.data()?;
    let output = output.to_string();
    py.detach(move || {
        let svg = spec.svg(&data).map_err(|e| e.to_string())?;
        lienzo::export::write(&svg, Path::new(&output)).map_err(|e| e.to_string())
    })
    .map_err(error)
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(svg, m)?)?;
    m.add_function(wrap_pyfunction!(save, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
