# Changelog

## [0.0.1] - 2026-12-08

### Added
- lienzo, from garnish-plot (garnish 0.0.1, with its history): the grammar of graphics, the
  gallery, colour science, layout, SVG with the spec inside, PDF and PNG export.
- `Data`: an Arrow record batch, units and labels from field metadata.
- `stat`: mean with SEM, SD or a 95 % CI (Student's t), normal and t quantiles, Pearson's r.
- The Python package (built from this repository with maturin; not on PyPI): plotnine-style figures and gallery charts from any
  Arrow table, a dict of columns or a CSV path.

### Changed (from garnish-plot)
- Tables are Arrow, not garnish's `Table`; quantiles and densities are kitchen-math's.
- Brackets take their p-values (`annotate::brackets`); the tests stay with the analysis (garnish).
- The plot catalog (which plot fits which data and test) stays in garnish.
- The SVG metadata id is `lienzo-figure` (was `garnish-figure`).
