"""Chart data is reduced in the worker, so a large input draws as a few rows."""

import unittest

import numpy as np
import pandas as pd

from pipeline.chart import chart_frame


class ChartFrameTests(unittest.TestCase):
    def test_a_histogram_bins_every_row(self):
        frame = pd.DataFrame({"miles": np.arange(1_000_000) % 10, "other": 1})
        out = chart_frame(frame, {"mark": "histogram", "y": "miles", "bins": 5})
        self.assertEqual(list(out.columns), ["bin", "count"])
        self.assertEqual(len(out), 5)
        self.assertEqual(int(out["count"].sum()), 1_000_000)
        self.assertEqual(out["bin"].iloc[0], "0–1.80")

    def test_outliers_fall_in_end_bins_so_the_middle_has_detail(self):
        values = np.concatenate([np.linspace(0, 10, 100_000), [10_000.0, -500.0]])
        out = chart_frame(pd.DataFrame({"miles": values}), {"mark": "histogram", "y": "miles", "bins": 10})
        self.assertEqual(int(out["count"].sum()), len(values))
        self.assertTrue(out["bin"].iloc[0].startswith("< "))
        self.assertTrue(out["bin"].iloc[-1].startswith("≥ "))
        middle = out.iloc[1:-1]
        self.assertEqual(len(middle), 10)
        # No single middle bin holds nearly everything.
        self.assertLess(middle["count"].max(), 0.2 * len(values))

    def test_bars_sum_per_x_and_series(self):
        frame = pd.DataFrame(
            {
                "month": ["Jan", "Jan", "Feb", "Jan"],
                "region": ["N", "N", "N", "S"],
                "qty": [1, 2, 4, 5],
            }
        )
        out = chart_frame(frame, {"mark": "bar", "x": "month", "y": "qty", "series": "region"})
        self.assertEqual(len(out), 3)
        jan_n = out[(out["month"] == "Jan") & (out["region"] == "N")]["qty"].iloc[0]
        self.assertEqual(jan_n, 3)
        # First-seen x order is kept, so a time axis stays in order.
        self.assertEqual(list(out["month"].drop_duplicates()), ["Jan", "Feb"])

    def test_several_values_and_scatter_pass_through(self):
        frame = pd.DataFrame({"x": [1, 1, 2], "a": [1, 2, 3], "b": [4, 5, 6]})
        out = chart_frame(frame, {"mark": "line", "x": "x", "ys": "a, b"})
        self.assertEqual(out["a"].tolist(), [3, 3])
        self.assertEqual(out["b"].tolist(), [9, 6])
        scatter = chart_frame(frame, {"mark": "scatter", "x": "x", "y": "a"})
        self.assertEqual(len(scatter), 3)

    def test_no_x_or_a_missing_column_passes_through(self):
        frame = pd.DataFrame({"a": [1, 2]})
        self.assertEqual(len(chart_frame(frame, {"mark": "bar", "x": "", "y": "a"})), 2)
        self.assertEqual(len(chart_frame(frame, {"mark": "bar", "x": "zzz", "y": "a"})), 2)


if __name__ == "__main__":
    unittest.main()
