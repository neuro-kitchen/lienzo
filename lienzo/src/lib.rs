//! lienzo: figures in the grammar of graphics (ggplot2's idioms) over Arrow tables, and a gallery
//! of charts, drawn to SVG, PDF and PNG in pure Rust.
//!
//! - [`data`]: the data a figure reads ([`Data`], an Arrow record batch; units and labels from
//!   its fields' metadata).
//! - [`build`]: each layer's stat and position, giving marks; any layer's data as a table.
//! - [`layout`]: computed layers to a [`scene::Scene`] of shapes in pixels, in a [`theme`].
//! - [`scale`]: data to pixels (linear, log10, bands) and nice ticks.
//! - [`svg`]: scenes as SVG, the figure's spec kept inside; [`render_svg`] does it all.
//! - [`export`]: SVG to PDF and PNG (features `pdf`, `png`), by a path's extension.
//! - [`gallery`]: plots that are not layers of the grammar (density, Q–Q, correlation matrices,
//!   treemap, sankey, …) from a [`Chart`], in the same theme, style and palette.
//! - [`drawing`]: either of the two from one JSON spec ([`Drawing`]), drawn the same way.
//! - [`color`]: colour science for palettes (Lab, ΔE, colour-vision simulation, harmonies).
//! - [`annotate`]: significance brackets labelled from their p-values (lienzo runs no tests).
//! - [`stat`]: the summaries a figure draws itself (mean with SEM, SD or a 95 % CI), the normal
//!   and t quantiles, Pearson's r; quantiles and densities are kitchen-math's.
//! - [`spec`]: the figure as data (aesthetics, layers of geoms, stats and positions, scales,
//!   labels, theme); [`builder`]: the same in ggplot's idioms (`figure() + geom_point()`).
//!
//! Every type of a figure or chart is plain serde data with a JSON Schema (schemars), versioned
//! ([`FIGURE_VERSION`], [`CHART_VERSION`]): Rust, Python and any app carry the same specs.

// `!(x > 0.0)` is deliberate: it is also true for NaN. Numerical loops index several arrays by the
// same counter, as the formulas are written (kitchen-math's rule).
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::needless_range_loop)]

pub mod annotate;
pub mod build;
pub mod builder;
pub mod color;
pub mod data;
pub mod drawing;
mod error;
pub mod export;
pub mod gallery;
pub mod layout;
pub mod scale;
pub mod scene;
pub mod spec;
pub mod stat;
pub mod svg;
pub mod theme;

pub use annotate::{BracketLabel, brackets};
pub use build::{Built, build};
pub use data::{Column, Data};
pub use drawing::Drawing;
pub use error::{PlotError, PlotResult};
pub use gallery::{CHART_VERSION, Chart, ChartKind};
pub use spec::{
    Aes, Bracket, FIGURE_VERSION, Facet, Figure, Geom, Interval, Layer, LegendPosition, NumberFormat, PlotStyle,
    Position, Stat, Style, ThemeName, TickDirection,
};

/// `figure` drawn from `table` as SVG, its spec kept in the SVG's metadata.
pub fn render_svg(figure: &Figure, table: &Data) -> PlotResult<String> {
    let built = build(figure, table)?;
    let scene = layout::layout(&built, figure);
    let spec = serde_json::to_string(figure).map_err(|e| PlotError::Figure(e.to_string()))?;
    Ok(svg::to_svg(&scene, Some(&spec)))
}
