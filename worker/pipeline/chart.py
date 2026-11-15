"""Reduce a chart's input in pandas before it goes to the window.

The window draws at most a capped table window, so a chart over a large
input must arrive already reduced:

- histogram: count every value in equal-width bins; the reply is
  ``bin`` and ``count``.
- bar, line, area, pie with an x column: sum every numeric column per x
  (and per series), keeping the first-seen order of x.
- anything else (scatter, no x, a missing column): the input as it is.
"""

from __future__ import annotations

from typing import Any

import numpy as np
import pandas as pd

SUMMED_MARKS = ("bar", "line", "area", "pie")


def _names(params: dict[str, Any]) -> list[str]:
    ys = [part.strip() for part in str(params.get("ys") or "").split(",") if part.strip()]
    y = str(params.get("y") or "").strip()
    if not ys and y:
        ys = [y]
    return ys


def _short(value: float) -> str:
    if abs(value - round(value)) < 1e-4:
        return f"{value:.0f}"
    return f"{value:.2f}"


def histogram_frame(values: pd.Series, bins: int) -> pd.DataFrame:
    """Equal-width bins over the 0.5th to 99.5th percentile.

    A few extreme values (a 10,000-mile taxi trip) would otherwise stretch
    the range so far that nearly every row lands in one bin. Values outside
    the range are counted in an end bin each, labeled ``< low`` and
    ``≥ high``, so no row is dropped.
    """
    numbers = pd.to_numeric(values, errors="coerce").dropna().to_numpy(dtype=float)
    numbers = numbers[np.isfinite(numbers)]
    if numbers.size == 0:
        return pd.DataFrame({"bin": [], "count": []})
    low, high = (float(v) for v in np.quantile(numbers, [0.005, 0.995]))
    if high <= low:
        low, high = float(numbers.min()), float(numbers.max())
    if high <= low:
        return pd.DataFrame({"bin": [f"{_short(low)}–{_short(low + 1)}"], "count": [int(numbers.size)]})
    below = int((numbers < low).sum())
    above = int((numbers > high).sum())
    inside = numbers[(numbers >= low) & (numbers <= high)]
    counts, edges = np.histogram(inside, bins=bins, range=(low, high))
    labels = [f"{_short(edges[i])}–{_short(edges[i + 1])}" for i in range(len(counts))]
    counts = counts.astype("int64").tolist()
    if below:
        labels.insert(0, f"< {_short(low)}")
        counts.insert(0, below)
    if above:
        labels.append(f"≥ {_short(high)}")
        counts.append(above)
    return pd.DataFrame({"bin": labels, "count": pd.Series(counts, dtype="int64")})


def chart_frame(frame: Any, params: dict[str, Any]) -> Any:
    if not isinstance(frame, pd.DataFrame):
        return frame
    mark = str(params.get("mark") or "line")
    names = [name for name in _names(params) if name in frame.columns]
    if mark == "histogram":
        if not names:
            return frame
        try:
            bins = int(params.get("bins") or 10)
        except (TypeError, ValueError):
            bins = 10
        return histogram_frame(frame[names[0]], max(1, min(bins, 200)))
    if mark not in SUMMED_MARKS:
        return frame
    x = str(params.get("x") or "").strip()
    series = str(params.get("series") or "").strip()
    if not x or x not in frame.columns or not names:
        return frame
    keys = [x] + ([series] if series and series in frame.columns and series != x else [])
    if not any(pd.api.types.is_numeric_dtype(frame[name]) for name in names if name not in keys):
        return frame
    # Every numeric column is summed, not only this chart's: the window
    # shares the reply with sibling charts on the same input.
    numeric = [
        name
        for name in frame.columns
        if name not in keys and pd.api.types.is_numeric_dtype(frame[name])
    ]
    # sort=False keeps first-seen order; dropna=False keeps an empty x.
    return frame.groupby(keys, sort=False, dropna=False, as_index=False)[numeric].sum()
