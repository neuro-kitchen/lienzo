import json

import pytest

from lienzo import aes, chart, geom_bar, geom_errorbar, geom_point, ggplot, jitter, labs

RATES = {"condition": ["wt", "wt", "wt", "ko", "ko", "ko"], "rate": [1.0, 2.0, 3.0, 4.0, 6.0, 8.0]}


def figure():
    return (ggplot(aes(x="condition", y="rate")) + geom_bar() + geom_errorbar()
            + geom_point(position=jitter(0.2)) + labs(title="Rates"))


def test_figures_are_data_and_draw_from_columns(tmp_path):
    fig = figure()
    spec = json.loads(fig.to_json())
    assert [layer["geom"] for layer in spec["layers"]] == ["bar", "error_bar", "point"]
    svg = fig.svg(RATES)
    assert svg.startswith("<svg") and "Rates" in svg
    fig.save(RATES, tmp_path / "rates.svg")
    assert (tmp_path / "rates.svg").read_text().startswith("<svg")
    assert fig.data(RATES)._repr_svg_() == svg


def test_a_csv_path_draws_the_same(tmp_path):
    table = tmp_path / "rates.csv"
    table.write_text("condition,rate\nwt,1\nwt,2\nwt,3\nko,4\nko,6\nko,8\n")
    assert figure().svg(table) == figure().svg(RATES)


def test_arrow_tables_draw_the_same():
    pl = pytest.importorskip("polars")
    assert figure().svg(pl.DataFrame(RATES)) == figure().svg(RATES)


def test_gallery_charts_draw():
    svg = chart("density", y="rate", group="condition").svg(RATES)
    assert svg.startswith("<svg")
