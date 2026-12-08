"""Figures in ggplot's grammar, drawn in Rust.

A figure is built with ``+``, as in ggplot2 and plotnine, and is plain data (the JSON spec lienzo
reads): it saves, versions and reopens. Drawing, statistics and export (SVG, PDF, PNG) happen in
Rust; nothing here draws.

The data is any table that speaks Arrow (a Polars or pandas DataFrame, a PyArrow table), a dict
of columns, or the path of a CSV file.

>>> fig = (ggplot(aes(x="condition", y="rate", color="genotype"))
...        + geom_bar() + geom_errorbar() + geom_point(position=jitter(0.25), alpha=0.6)
...        + labs(title="Firing rate", y="rate (Hz)"))
>>> fig.save(df, "rates.pdf")  # doctest: +SKIP

Bound to its data (``fig.data(df)``), a figure shows itself in Jupyter and marimo.
"""

from __future__ import annotations

import copy
import json
from dataclasses import dataclass, field
from typing import Any

import csv
import os

from lienzo import _native

__all__ = [
    "Chart",
    "aes",
    "chart",
    "bracket",
    "dodge",
    "facet_grid",
    "facet_wrap",
    "geom_bar",
    "geom_boxplot",
    "geom_errorbar",
    "geom_histogram",
    "geom_line",
    "geom_point",
    "geom_violin",
    "ggplot",
    "jitter",
    "labs",
    "scale_y_log10",
    "stars",
    "stat_summary",
    "theme_cell",
    "theme_dark",
    "theme_minimal",
    "theme_nature",
    "theme_science",
    "ylim",
]


def _columns_of_csv(path: str) -> dict[str, list]:
    """A CSV file's columns: numbers where every value parses as one, else text."""
    with open(path, newline="") as f:
        rows = list(csv.reader(f, delimiter="\t" if path.endswith((".tsv", ".tab")) else ","))
    if not rows:
        return {}
    header, body = rows[0], rows[1:]
    columns: dict[str, list] = {}
    for i, name in enumerate(header):
        raw = [r[i] if i < len(r) else "" for r in body]
        try:
            columns[name] = [float(v) if v.strip() else None for v in raw]
        except ValueError:
            columns[name] = raw
    return columns


def _data(data: Any) -> Any:
    """What the native side reads: an Arrow table as it is, a dict of columns, or a CSV path read."""
    if isinstance(data, (str, os.PathLike)):
        path = os.fspath(data)
        if path.endswith((".parquet", ".arrow", ".feather", ".ipc")):
            import pyarrow.parquet as pq  # only for files Python cannot read alone
            import pyarrow.feather as feather
            return pq.read_table(path) if path.endswith(".parquet") else feather.read_table(path)
        return _columns_of_csv(path)
    if hasattr(data, "__arrow_c_stream__") or isinstance(data, dict):
        return data
    raise TypeError("data: an Arrow table (Polars, pandas with pyarrow, PyArrow), a dict of columns, or a CSV path")

FIGURE_VERSION = 1


def aes(x: str | None = None, y: str | None = None, color: str | None = None, group: str | None = None,
        ymin: str | None = None, ymax: str | None = None) -> dict[str, str]:
    """Columns mapped to what marks show."""
    return {k: v for k, v in dict(x=x, y=y, color=color, group=group, ymin=ymin, ymax=ymax).items() if v}


def jitter(width: float = 0.3, height: float = 0.0, seed: int = 0) -> dict[str, Any]:
    """Random offsets of ±width/2 of the band (seeded: the same figure every time)."""
    return {"position": "jitter", "width": width, "height": height, "seed": seed}


def dodge(width: float = 0.8) -> dict[str, Any]:
    """Colours side by side within each x."""
    return {"position": "dodge", "width": width}


@dataclass
class Layer:
    geom: str
    mapping: dict[str, str] = field(default_factory=dict)
    stat: dict[str, Any] | None = None
    position: dict[str, Any] | None = None
    style: dict[str, Any] = field(default_factory=dict)

    def spec(self) -> dict[str, Any]:
        out: dict[str, Any] = {"geom": self.geom, "aes": self.mapping, "style": self.style}
        if self.stat is not None:
            out["stat"] = self.stat
        if self.position is not None:
            out["position"] = self.position
        return out


def _layer(geom: str, mapping: dict[str, str] | None, position: dict[str, Any] | None, size: float | None,
           alpha: float | None, width: float | None, color: str | None, stat: dict[str, Any] | None = None) -> Layer:
    style = {k: v for k, v in dict(size=size, alpha=alpha, width=width, color=color).items() if v is not None}
    return Layer(geom, mapping or {}, stat, position, style)


def geom_point(mapping=None, *, position=None, size=None, alpha=None, color=None) -> Layer:
    return _layer("point", mapping, position, size, alpha, None, color)


def geom_line(mapping=None, *, size=None, alpha=None, color=None) -> Layer:
    return _layer("line", mapping, None, size, alpha, None, color)


def geom_bar(mapping=None, *, interval="mean_sem", position=None, width=None, alpha=None, color=None) -> Layer:
    """Bars of each group's mean (from zero)."""
    return _layer("bar", mapping, position, None, alpha, width, color, {"stat": "summary", "interval": interval})


def geom_errorbar(mapping=None, *, interval="mean_sem", position=None, width=None, size=None, color=None) -> Layer:
    """Mean ± SEM per group (``interval``: mean_sem, mean_sd, mean_ci)."""
    return _layer("error_bar", mapping, position, size, None, width, color, {"stat": "summary", "interval": interval})


def geom_boxplot(mapping=None, *, position=None, width=None, alpha=None, color=None) -> Layer:
    return _layer("box_plot", mapping, position, None, alpha, width, color)


def geom_violin(mapping=None, *, position=None, width=None, alpha=None, color=None, points: int = 48) -> Layer:
    return _layer("violin", mapping, position, None, alpha, width, color, {"stat": "density", "points": points})


def stars(p: float) -> str:
    """Format a p-value as significance stars."""
    if p < 0.001:
        return "***"
    if p < 0.01:
        return "**"
    if p < 0.05:
        return "*"
    return "ns"


def bracket(start: str, end: str, label: str, *, y: float | None = None) -> _Option:
    """Add a significance bracket comparing two x levels."""
    entry: dict[str, Any] = {"start": start, "end": end, "label": label}
    if y is not None:
        entry["y"] = y
    return _Option(lambda s: s.setdefault("brackets", []).append(entry))


def facet_wrap(by: str, *, ncol: int | None = None) -> _Option:
    spec: dict[str, Any] = {"facet": "wrap", "by": by}
    if ncol is not None:
        spec["ncol"] = ncol
    return _Option(lambda s: s.__setitem__("facet", spec))


def facet_grid(*, rows: str | None = None, cols: str | None = None) -> _Option:
    spec: dict[str, Any] = {"facet": "grid"}
    if rows is not None:
        spec["rows"] = rows
    if cols is not None:
        spec["cols"] = cols
    return _Option(lambda s: s.__setitem__("facet", spec))


def theme_nature() -> _Option:
    return _Option(lambda s: s.__setitem__("theme", "nature"))


def theme_science() -> _Option:
    return _Option(lambda s: s.__setitem__("theme", "science"))


def theme_cell() -> _Option:
    return _Option(lambda s: s.__setitem__("theme", "cell"))


def theme_minimal() -> _Option:
    return _Option(lambda s: s.__setitem__("theme", "minimal"))


def geom_histogram(mapping=None, *, bins: int = 30, alpha=None, color=None) -> Layer:
    return _layer("histogram", mapping, None, None, alpha, None, color, {"stat": "bin", "bins": bins})


def stat_summary(geom: str = "point", interval: str = "mean_sem", mapping=None, **style) -> Layer:
    """Means with an interval, drawn by ``geom`` (point, bar, error_bar)."""
    return _layer(geom, mapping, None, style.get("size"), style.get("alpha"), style.get("width"), style.get("color"),
                  {"stat": "summary", "interval": interval})


@dataclass
class _Option:
    """Something added with ``+`` that changes the figure rather than adding a layer."""

    apply: Any


def labs(title: str | None = None, x: str | None = None, y: str | None = None, color: str | None = None) -> _Option:
    def apply(fig: "Figure") -> None:
        fig.labels.update({k: v for k, v in dict(title=title, x=x, y=y, color=color).items() if v is not None})
    return _Option(apply)


def scale_y_log10() -> _Option:
    return _Option(lambda fig: fig.scales["y"].update(transform="log10"))


def ylim(low: float, high: float) -> _Option:
    return _Option(lambda fig: fig.scales["y"].update(limits=[low, high]))


def theme_dark() -> _Option:
    return _Option(lambda fig: setattr(fig, "theme", "dark"))


class Figure:
    """A figure: a mapping, layers added with ``+``, labels, scales, theme and size."""

    def __init__(self, mapping: dict[str, str] | None = None, *, width: float = 640, height: float = 420):
        self.mapping = mapping or {}
        self.layers: list[Layer] = []
        self.labels: dict[str, str] = {}
        self.scales: dict[str, dict[str, Any]] = {"x": {}, "y": {}}
        self.theme = "light"
        self.width, self.height = width, height
        self._table: Any = None

    def __add__(self, other: Layer | _Option) -> "Figure":
        fig = copy.deepcopy(self)
        if isinstance(other, Layer):
            fig.layers.append(other)
        elif isinstance(other, _Option):
            other.apply(fig)
        else:
            return NotImplemented
        return fig

    def spec(self) -> dict[str, Any]:
        """The figure as lienzo's data."""
        return {
            "schema_version": FIGURE_VERSION,
            "aes": self.mapping,
            "layers": [layer.spec() for layer in self.layers],
            "x": self.scales["x"],
            "y": self.scales["y"],
            "labels": self.labels,
            "theme": self.theme,
            "width": self.width,
            "height": self.height,
        }

    def to_json(self) -> str:
        return json.dumps(self.spec())

    def data(self, data: Any) -> "Figure":
        """The figure bound to its data, for display (``_repr_svg_``)."""
        fig = copy.copy(self)
        fig._table = data
        return fig

    def svg(self, data: Any = None) -> str:
        source = data if data is not None else self._table
        if source is None:
            raise ValueError("no data: pass it, or bind it with .data(df)")
        return _native.svg(self.to_json(), _data(source))

    def save(self, data: Any, output: str) -> None:
        """Draws the figure from ``data`` into ``output`` (.svg, .pdf or .png)."""
        _native.save(self.to_json(), _data(data), os.fspath(output))

    def _repr_svg_(self) -> str | None:
        return self.svg() if self._table is not None else None


def ggplot(mapping: dict[str, str] | None = None, **size) -> Figure:
    """A new figure, as ggplot2's ``ggplot(aes(...))``."""
    return Figure(mapping, **size)


CHART_VERSION = 1


@dataclass
class Chart:
    """A gallery chart (density, heatmap, treemap, sankey, 3-D scatter, ...): the plots that are
    not layers of the grammar, as one spec. Fields are lienzo's ``Chart``'s."""

    spec: dict[str, Any]
    _table: Any = field(default=None, repr=False)

    def to_json(self) -> str:
        return json.dumps(self.spec)

    def data(self, data: Any) -> "Chart":
        """The chart bound to its data, for display (``_repr_svg_``)."""
        return Chart(dict(self.spec), data)

    def svg(self, data: Any = None) -> str:
        source = data if data is not None else self._table
        if source is None:
            raise ValueError("no data: pass it, or bind it with .data(df)")
        return _native.svg(self.to_json(), _data(source))

    def save(self, data: Any, output: str) -> None:
        """Draws the chart from ``data`` into ``output`` (.svg, .pdf or .png)."""
        _native.save(self.to_json(), _data(data), os.fspath(output))

    def _repr_svg_(self) -> str | None:
        return self.svg() if self._table is not None else None


def chart(kind: str, **fields: Any) -> Chart:
    """A gallery chart of ``kind`` (``"density"``, ``"heatmap"``, ``"sankey"``, ...) with its
    columns (``x``, ``y``, ``z``, ``group``, ``columns``) and look (``theme``, ``palette``,
    ``width``, ``height``, ``title``).

    >>> chart("sankey", x="from", group="to", y="count").save("flows.csv", "flows.svg")  # doctest: +SKIP
    """
    return Chart({"schema_version": CHART_VERSION, "kind": kind, **{k: v for k, v in fields.items() if v is not None}})
