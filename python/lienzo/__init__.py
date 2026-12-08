"""lienzo: figures in the grammar of graphics, drawn in Rust.

>>> from lienzo import ggplot, aes, geom_point, labs
>>> (ggplot(aes(x="dose", y="response")) + geom_point() + labs(title="Dose")).save(df, "dose.svg")  # doctest: +SKIP
"""

from lienzo import plot
from lienzo._native import __version__
from lienzo.plot import *  # noqa: F403
from lienzo.plot import __all__ as _plot_all

__all__ = ["__version__", "plot", *_plot_all]
