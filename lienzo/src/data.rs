//! The data a figure reads: an Arrow [`RecordBatch`]. pandas, Polars and PyArrow hand theirs
//! over without a copy, and any Arrow table works from Rust. A column's unit and label, when its
//! field's metadata has them (`unit` / `label`, or kitchen's `kitchen.unit` / `kitchen.label`),
//! make its axis title: `rate (Hz)`.

use std::sync::Arc;

use arrow::array::{Array, ArrayRef, AsArray, Float64Array, StringArray};
use arrow::compute::cast;
use arrow::datatypes::{DataType, Field, Float64Type, Schema};
use arrow::record_batch::RecordBatch;

use crate::error::{PlotError, PlotResult};

/// A column to build [`Data`] from.
#[derive(Debug, Clone, PartialEq)]
pub enum Column {
    F64(Vec<f64>),
    Text(Vec<String>),
}

/// A table of named columns of the same length.
#[derive(Debug, Clone)]
pub struct Data {
    batch: RecordBatch,
}

impl From<RecordBatch> for Data {
    fn from(batch: RecordBatch) -> Self {
        Self { batch }
    }
}

impl Data {
    /// `columns`, by name (all of one length).
    pub fn from_columns<S: AsRef<str>>(columns: Vec<(S, Column)>) -> PlotResult<Self> {
        let (fields, arrays): (Vec<Field>, Vec<ArrayRef>) = columns
            .into_iter()
            .map(|(name, c)| match c {
                Column::F64(v) => {
                    (Field::new(name.as_ref(), DataType::Float64, true), Arc::new(Float64Array::from(v)) as ArrayRef)
                }
                Column::Text(v) => {
                    (Field::new(name.as_ref(), DataType::Utf8, true), Arc::new(StringArray::from(v)) as ArrayRef)
                }
            })
            .unzip();
        Ok(Self { batch: RecordBatch::try_new(Arc::new(Schema::new(fields)), arrays)? })
    }

    /// The record batch underneath.
    pub fn batch(&self) -> &RecordBatch {
        &self.batch
    }

    /// Its rows.
    pub fn height(&self) -> usize {
        self.batch.num_rows()
    }

    /// Its column names, in order.
    pub fn names(&self) -> Vec<String> {
        self.batch.schema().fields().iter().map(|f| f.name().clone()).collect()
    }

    /// Whether it has `column`.
    pub fn has(&self, column: &str) -> bool {
        self.batch.schema().index_of(column).is_ok()
    }

    fn column(&self, column: &str) -> PlotResult<&ArrayRef> {
        self.batch
            .column_by_name(column)
            .ok_or_else(|| PlotError::Data(format!("no column `{column}` (have: {})", self.names().join(", "))))
    }

    /// Whether `column` holds numbers (by its type: text that would parse as numbers is text).
    pub fn is_numeric(&self, column: &str) -> bool {
        self.column(column).is_ok_and(|c| c.data_type().is_numeric())
    }

    /// `column` as numbers (`None`: missing, or not a finite number); yes or no as 1 or 0.
    pub fn values(&self, column: &str) -> PlotResult<Vec<Option<f64>>> {
        let c = self.column(column)?;
        if !c.data_type().is_numeric() && *c.data_type() != DataType::Boolean {
            return Err(PlotError::Data(format!("column `{column}` is {}, not numbers", c.data_type())));
        }
        let f = cast(c, &DataType::Float64)?;
        Ok(f.as_primitive::<Float64Type>().iter().map(|v| v.filter(|x| x.is_finite())).collect())
    }

    /// `column` as labels (any type, written as text; missing values as an empty label).
    pub fn labels(&self, column: &str) -> PlotResult<Vec<String>> {
        let c = cast(self.column(column)?, &DataType::Utf8)?;
        let s = c.as_string::<i32>();
        Ok((0..s.len()).map(|i| if s.is_null(i) { String::new() } else { s.value(i).to_string() }).collect())
    }

    /// `column`'s axis title: its label (else its name) with its unit (`rate (Hz)`).
    pub fn axis_label(&self, column: &str) -> String {
        let schema = self.batch.schema();
        let Ok(field) = schema.field_with_name(column) else { return column.to_string() };
        let meta = field.metadata();
        let get = |k: &str| meta.get(k).or_else(|| meta.get(&format!("kitchen.{k}"))).filter(|v| !v.is_empty());
        let name = get("label").cloned().unwrap_or_else(|| column.to_string());
        match get("unit") {
            Some(unit) => format!("{name} ({unit})"),
            None => name,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn columns_read_as_numbers_and_labels() {
        let d = Data::from_columns(vec![
            ("g", Column::Text(vec!["a".into(), "b".into()])),
            ("y", Column::F64(vec![1.0, f64::NAN])),
        ])
        .unwrap();
        assert_eq!(d.height(), 2);
        assert_eq!(d.values("y").unwrap(), vec![Some(1.0), None]);
        assert_eq!(d.labels("g").unwrap(), vec!["a", "b"]);
        assert!(d.values("g").is_err() && d.values("z").is_err());
        assert!(d.is_numeric("y") && !d.is_numeric("g"));
    }

    #[test]
    fn axis_titles_carry_the_unit() {
        let meta = HashMap::from([("kitchen.unit".to_string(), "Hz".to_string())]);
        let field = Field::new("rate", DataType::Float64, true).with_metadata(meta);
        let batch =
            RecordBatch::try_new(Arc::new(Schema::new(vec![field])), vec![Arc::new(Float64Array::from(vec![1.0]))])
                .unwrap();
        assert_eq!(Data::from(batch).axis_label("rate"), "rate (Hz)");
    }
}
