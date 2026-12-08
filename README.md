# lienzo

Figures in the grammar of graphics, drawn in Rust. A figure is data mapped to marks: columns to
aesthetics (x, y, colour, group), layers of geoms (points, lines, bars, error bars, boxes,
violins, histograms) after a stat (identity, a summary, bins) and a position (dodge, jitter),
then scales, labels, facets and a theme. ggplot2's idioms, in Rust and Python. A gallery adds the
charts that are not layers: densities, ridgelines, Q–Q, correlograms, heat maps, treemaps,
sankeys, radar, waffles, 3-D scatter and more.

Figures are written as SVG, PDF and PNG, with no browser and no system libraries. The spec is
plain JSON with a JSON Schema and a version, and it is kept inside every SVG, so a figure reopens
and restyles later.

## Python

Not on PyPI yet: build it from this repository (Python 3.11 or newer).

```bash
pip install maturin
maturin develop --release
```

```python
import polars as pl
from lienzo import ggplot, aes, geom_bar, geom_errorbar, geom_point, jitter, labs, theme_nature

df = pl.read_csv("rates.csv")
fig = (ggplot(aes(x="condition", y="rate", color="genotype"))
       + geom_bar() + geom_errorbar() + geom_point(position=jitter(0.25), alpha=0.6)
       + labs(title="Firing rate", y="rate (Hz)") + theme_nature())
fig.save(df, "rates.pdf")
```

The data is any table that speaks Arrow (Polars, pandas with pyarrow, PyArrow: passed without a
copy), a dict of columns, or a CSV path. In Jupyter and marimo, `fig.data(df)` shows the figure.

## Rust

```toml
[dependencies]
lienzo = { version = "0.0.1", features = ["pdf", "png"] }
```

```rust
use lienzo::builder::*;

let fig = figure().aes(aes().x("condition").y("rate")).title("Firing rate") + geom_bar() + geom_errorbar();
let svg = lienzo::render_svg(&fig, &lienzo::Data::from(record_batch))?;
lienzo::export::write(&svg, "rates.pdf".as_ref())?;
```

`Data` is an Arrow `RecordBatch`. A column's unit and label come from its field's metadata
(`unit`, `label`), so axis titles read `rate (Hz)`.

## What it does not do

lienzo draws; it runs no statistical tests. A significance bracket takes its p-value from the
analysis that computed it (SciPy, statsmodels, R, garnish) and shows it as stars or exactly.
Summaries it draws itself (mean with SEM, SD or a 95 % CI), and its quantiles and densities come
from [kitchen-math](https://github.com/neuro-kitchen/kitchen-math).

## Part of neuro-kitchen

lienzo is the figure library of the [neuro-kitchen](https://github.com/neuro-kitchen) projects:
[garnish](https://github.com/neuro-kitchen/garnish) (statistics) draws its figures with it, and
any app can hand a live plot's data over to make a figure.

## Licence

MIT or Apache-2.0, at your choice.
