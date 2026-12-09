<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/neuro-kitchen/dsp-kitchen/main/assets/logo/neuro-kitchen-lockup-on-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/neuro-kitchen/dsp-kitchen/main/assets/logo/neuro-kitchen-lockup-on-light.svg">
    <img alt="neuro-kitchen" width="360" src="https://raw.githubusercontent.com/neuro-kitchen/dsp-kitchen/main/assets/logo/neuro-kitchen-lockup-on-light.svg">
  </picture>
</p>

# lienzo

[![crates.io](https://img.shields.io/crates/v/lienzo.svg)](https://crates.io/crates/lienzo)
[![docs.rs](https://img.shields.io/docsrs/lienzo)](https://docs.rs/lienzo)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#licence)
[![CI](https://github.com/neuro-kitchen/lienzo/actions/workflows/ci.yml/badge.svg)](https://github.com/neuro-kitchen/lienzo/actions/workflows/ci.yml)
[![Discord](https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/BSNxQrhVJ8)

Figures in the grammar of graphics (ggplot2's idioms) over Arrow tables, drawn to SVG, PDF and PNG
in pure Rust, with no browser and no system libraries. A figure is plain JSON, kept inside every
SVG, so it reopens and restyles later.

> [!WARNING]
> **Early development (0.0.x).** APIs change between releases.

## What you can do

| | |
|---|---|
| Map columns to aesthetics (x, y, colour, group) and stack layers of geoms: points, lines, bars, error bars, boxes, violins, histograms | [`builder`](https://docs.rs/lienzo/latest/lienzo/builder/), [`spec`](https://docs.rs/lienzo/latest/lienzo/spec/) |
| Stats and positions: identity, summaries (mean with SEM, SD or a 95 % CI), bins; dodge, seeded jitter | [`build`](https://docs.rs/lienzo/latest/lienzo/build/), [`stat`](https://docs.rs/lienzo/latest/lienzo/stat/) |
| Scales (linear, log10, bands), labels, facets and themes (`theme_nature`, …) | [`scale`](https://docs.rs/lienzo/latest/lienzo/scale/), [`theme`](https://docs.rs/lienzo/latest/lienzo/theme/) |
| Charts that are not layers: densities, ridgelines, Q–Q, correlograms, heat maps, treemaps, sankeys, radar, waffles, 3-D scatter | [`gallery`](https://docs.rs/lienzo/latest/lienzo/gallery/) |
| Significance brackets labelled from p-values you computed (lienzo runs no tests) | [`annotate`](https://docs.rs/lienzo/latest/lienzo/annotate/) |
| Palettes checked for colour-vision deficiency (Lab, ΔE, simulation) | [`color`](https://docs.rs/lienzo/latest/lienzo/color/) |
| Write SVG, PDF (`pdf` feature) and PNG (`png` feature) by the path's extension | [`export`](https://docs.rs/lienzo/latest/lienzo/export/) |
| Read and write figures and charts as versioned JSON with a JSON Schema | [`Drawing`](https://docs.rs/lienzo/latest/lienzo/drawing/) |

A column's unit and label come from its Arrow field's metadata (`unit`, `label`), so axis titles
read `rate (Hz)`. Quantiles and densities come from
[kitchen-math](https://github.com/neuro-kitchen/kitchen-math).

## Get it

| You want | Get it |
|---|---|
| Rust | `cargo add lienzo@0.0.1 --features pdf,png` |
| Python | From a clone (Python 3.11+; not on PyPI): `pip install maturin && maturin develop --release` |

Built on it: [garnish](https://github.com/neuro-kitchen/garnish) (statistics and figures) draws
every figure with lienzo, as `garnish plot` and `garnish.plot`.

## Quick start

Rust, from the builder's doc test (`lienzo/src/builder.rs`) and the gallery's test table
(`lienzo/src/gallery/tests.rs`):

```rust
use lienzo::builder::*;
use lienzo::{Column, Data};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fig = figure()
        .aes(aes().x("condition").y("rate"))
        .add(geom_bar())
        .add(geom_errorbar())
        .add(geom_point().position(jitter(0.25)).alpha(0.6))
        .title("Firing rate by condition");
    let data = Data::from_columns(vec![
        ("condition", Column::Text(["wt", "wt", "wt", "ko", "ko", "ko"].map(String::from).to_vec())),
        ("rate", Column::F64(vec![1.0, 2.0, 3.0, 4.0, 6.0, 8.0])),
    ])?;
    let svg = lienzo::render_svg(&fig, &data)?;
    lienzo::export::write(&svg, "rates.pdf".as_ref())?;   // feature `pdf`
    Ok(())
}
```

Any Arrow `RecordBatch` works too: `Data::from(batch)`.

Python, from `python/tests/test_plot.py`:

```python
from lienzo import aes, geom_bar, geom_errorbar, geom_point, ggplot, jitter, labs

rates = {"condition": ["wt", "wt", "wt", "ko", "ko", "ko"], "rate": [1.0, 2.0, 3.0, 4.0, 6.0, 8.0]}
fig = (ggplot(aes(x="condition", y="rate")) + geom_bar() + geom_errorbar()
       + geom_point(position=jitter(0.2)) + labs(title="Rates"))
fig.save(rates, "rates.svg")
```

The data is any table that speaks Arrow (Polars, pandas with pyarrow, PyArrow: passed without a
copy), a dict of columns, or a CSV path. In Jupyter and marimo, `fig.data(df)` shows the figure.

## Links

| | |
|---|---|
| API | [docs.rs/lienzo](https://docs.rs/lienzo) |
| Used by | [garnish](https://github.com/neuro-kitchen/garnish), in the [neuro-kitchen](https://github.com/neuro-kitchen) family |
| Changelog | [CHANGELOG.md](CHANGELOG.md) |
| Discord | <https://discord.gg/BSNxQrhVJ8> |
| Security | [SECURITY.md](SECURITY.md) |

## Licence

MIT or Apache-2.0, at your choice.
