//! Errors of figures.

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PlotError {
    /// The figure itself is wrong (no layers, a missing aesthetic).
    #[error("figure: {0}")]
    Figure(String),
    /// The data: a column that is not there, text where numbers are needed, columns of
    /// different lengths.
    #[error("data: {0}")]
    Data(String),
    /// Writing a figure to a file (PDF, PNG).
    #[error("export: {0}")]
    Export(String),
}

pub type PlotResult<T> = Result<T, PlotError>;

impl From<arrow::error::ArrowError> for PlotError {
    fn from(e: arrow::error::ArrowError) -> Self {
        Self::Data(e.to_string())
    }
}
