//! Chart marks drawn with GPUI Kit. The worker never sees these pixels.

use gpui_kit::component::chart::{BarChart, LineChart, PieChart};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Corners, Hsla, IntoElement, ParentElement as _, SharedString, Styled as _, div, px,
};
use serde_json::Value;

use graph::{Anchor, cell_text};

/// A tick value in few characters: 346114 is 346k, 1250000 is 1.25M, and
/// small values keep at most two decimals.
pub fn compact_number(value: f64) -> String {
    let abs = value.abs();
    let (scaled, suffix) = if abs >= 1e9 {
        (value / 1e9, "B")
    } else if abs >= 1e6 {
        (value / 1e6, "M")
    } else if abs >= 1e4 {
        (value / 1e3, "k")
    } else {
        (value, "")
    };
    // Whole numbers and values of 100 or more need no decimals.
    let text = if (scaled - scaled.round()).abs() < 1e-9 || scaled.abs() >= 100.0 {
        format!("{scaled:.0}")
    } else {
        let text = format!("{scaled:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    format!("{text}{suffix}")
}

/// Series colors for charts: the first five slots of a categorical palette
/// checked for color-blind separation, stepped for the light or dark
/// surface. Hues go in this fixed order, so a series keeps its color.
pub fn series_palette(dark: bool) -> [Hsla; 5] {
    let hex: [u32; 5] = if dark {
        [0x3987e5, 0xd95926, 0x199e70, 0xc98500, 0xd55181]
    } else {
        [0x2a78d6, 0xeb6834, 0x1baf7a, 0xeda100, 0xe87ba4]
    };
    hex.map(|value| gpui_kit::rgb(value).into())
}

/// Window offset of a placed title or legend inside a plot box.
/// `x` and `y` are fractions of the box. The anchor says which corner of the
/// element sits on that point.
pub fn placed_origin(
    anchor: Anchor,
    x: f32,
    y: f32,
    box_w: f32,
    box_h: f32,
    element_w: f32,
    element_h: f32,
) -> (f32, f32) {
    let point = match anchor {
        Anchor::TopStart => (x * box_w, y * box_h),
        Anchor::Top => (x * box_w - element_w * 0.5, y * box_h),
        Anchor::TopEnd => (x * box_w - element_w, y * box_h),
        Anchor::Start => (x * box_w, y * box_h - element_h * 0.5),
        Anchor::Center => (x * box_w - element_w * 0.5, y * box_h - element_h * 0.5),
        Anchor::End => (x * box_w - element_w, y * box_h - element_h * 0.5),
        Anchor::BottomStart => (x * box_w, y * box_h - element_h),
        Anchor::Bottom => (x * box_w - element_w * 0.5, y * box_h - element_h),
        Anchor::BottomEnd => (x * box_w - element_w, y * box_h - element_h),
    };
    (point.0, point.1)
}

#[derive(Clone, Debug)]
pub struct PlotPoint {
    pub x: String,
    pub y: f32,
    pub series: String,
    pub index: usize,
    /// "left" or "right". GPUI Chart draws one y axis, so right is a second plot.
    pub axis: String,
}

pub fn points_from(
    columns: &[String],
    rows: &[Vec<Value>],
    x_name: &str,
    y_name: &str,
    series_name: &str,
) -> Result<Vec<PlotPoint>, String> {
    if y_name.is_empty() {
        return Err("Choose a value column".into());
    }
    let y_index = columns
        .iter()
        .position(|column| column == y_name)
        .ok_or_else(|| format!("{y_name} is not a column"))?;
    let x_index = columns.iter().position(|column| column == x_name);
    let series_index = if series_name.is_empty() {
        None
    } else {
        Some(
            columns
                .iter()
                .position(|column| column == series_name)
                .ok_or_else(|| format!("{series_name} is not a column"))?,
        )
    };
    let mut points = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let Some(raw) = row.get(y_index) else {
            continue;
        };
        if raw.is_null() {
            continue;
        }
        let y = match raw {
            Value::Number(number) => number.as_f64().map(|number| number as f32),
            Value::String(text) => text.parse().ok(),
            _ => None,
        };
        let Some(y) = y else {
            return Err(format!("{y_name} is not numeric"));
        };
        let x = x_index
            .and_then(|index| row.get(index))
            .map(cell_text)
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| index.to_string());
        let series = series_index
            .and_then(|index| row.get(index))
            .map(cell_text)
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| y_name.to_string());
        points.push(PlotPoint {
            x,
            y,
            series,
            index,
            axis: "left".into(),
        });
    }
    if points.is_empty() {
        return Err(format!("{y_name} has no numbers"));
    }
    Ok(points)
}

/// The points a chart node draws, read from its settings the same way on
/// the card and in the Chart tab: `ys` (several values) wins over `y`, and
/// `y_axes` puts a value on the right axis. The result is shaped for the
/// mark by [`shape_for_mark`].
pub fn points_for_node(
    columns: &[String],
    rows: &[Vec<Value>],
    node: &graph::Node,
) -> Result<(Vec<PlotPoint>, Option<String>), String> {
    let split = |text: String| -> Vec<String> {
        text.split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect()
    };
    let mut y_names = split(node.param_str("ys"));
    let y = node.param_str("y");
    if y_names.is_empty() && !y.is_empty() {
        y_names.push(y);
    }
    let axes: Vec<(String, String)> = split(node.param_str("y_axes"))
        .into_iter()
        .filter_map(|part| {
            let (name, axis) = part.split_once(':')?;
            let axis = if axis.trim() == "right" {
                "right"
            } else {
                "left"
            };
            Some((name.trim().to_string(), axis.to_string()))
        })
        .collect();
    let mark = node.param_str("mark");
    let bins = node.param_i64("bins").unwrap_or(10).clamp(1, 200) as usize;
    // The worker bins a histogram over every row and sends `bin` and
    // `count`. Draw those bins as they are.
    if mark == "histogram" && columns == ["bin", "count"] {
        let points = points_from(columns, rows, "bin", "count", "")?
            .into_iter()
            .enumerate()
            .map(|(index, mut point)| {
                point.index = index;
                point
            })
            .collect();
        return Ok((points, None));
    }
    let points = points_for_encodings(
        columns,
        rows,
        &node.param_str("x"),
        &y_names,
        &node.param_str("series"),
        &axes,
    )?;
    Ok(shape_for_mark(points, &mark, bins))
}

/// Make the points fit the mark.
///
/// A histogram counts the values in `bins` equal-width ranges. A bar, line
/// or area with several rows on one x (in one series) sums them, so no mark
/// hides another; the note says so. Other marks pass through.
pub fn shape_for_mark(
    points: Vec<PlotPoint>,
    mark: &str,
    bins: usize,
) -> (Vec<PlotPoint>, Option<String>) {
    if mark == "histogram" {
        return (histogram(&points, bins.max(1)), None);
    }
    if !matches!(mark, "bar" | "line" | "area") {
        return (points, None);
    }
    let mut out: Vec<PlotPoint> = Vec::new();
    let mut summed = false;
    for point in points {
        if let Some(existing) = out.iter_mut().find(|item| {
            item.x == point.x && item.series == point.series && item.axis == point.axis
        }) {
            existing.y += point.y;
            summed = true;
        } else {
            out.push(point);
        }
    }
    let note = summed.then(|| "Rows that share an x value are summed.".to_string());
    (out, note)
}

fn histogram(points: &[PlotPoint], bins: usize) -> Vec<PlotPoint> {
    let values: Vec<f32> = points
        .iter()
        .map(|point| point.y)
        .filter(|y| y.is_finite())
        .collect();
    let Some(min) = values.iter().copied().reduce(f32::min) else {
        return Vec::new();
    };
    let max = values.iter().copied().fold(min, f32::max);
    let width = if max > min {
        (max - min) / bins as f32
    } else {
        1.0
    };
    let bins = if max > min { bins } else { 1 };
    let mut counts = vec![0usize; bins];
    for value in &values {
        let slot = (((value - min) / width) as usize).min(bins - 1);
        counts[slot] += 1;
    }
    let short = |value: f32| {
        if value.fract().abs() < 1e-4 {
            format!("{value:.0}")
        } else {
            format!("{value:.2}")
        }
    };
    counts
        .iter()
        .enumerate()
        .map(|(index, count)| {
            let low = min + width * index as f32;
            PlotPoint {
                x: format!("{}–{}", short(low), short(low + width)),
                y: *count as f32,
                series: "count".into(),
                index,
                axis: "left".into(),
            }
        })
        .collect()
}

pub fn points_for_encodings(
    columns: &[String],
    rows: &[Vec<Value>],
    x_name: &str,
    y_names: &[String],
    series_name: &str,
    axes: &[(String, String)],
) -> Result<Vec<PlotPoint>, String> {
    let names = if y_names.is_empty() {
        vec![String::new()]
    } else {
        y_names.to_vec()
    };
    let mut all = Vec::new();
    for y_name in &names {
        let mut part = points_from(columns, rows, x_name, y_name, series_name)?;
        let axis = axes
            .iter()
            .find(|(name, _)| name == y_name)
            .map(|(_, axis)| axis.clone())
            .unwrap_or_else(|| "left".into());
        for point in &mut part {
            if names.len() > 1 {
                point.series = if series_name.is_empty() {
                    y_name.clone()
                } else {
                    format!("{y_name} · {}", point.series)
                };
            }
            point.axis = axis.clone();
        }
        all.extend(part);
    }
    Ok(all)
}

#[allow(clippy::too_many_arguments)]
pub fn feature_chart(
    mark: &str,
    points: Vec<PlotPoint>,
    colors: [Hsla; 5],
    foreground: Hsla,
    reduced_motion: bool,
    interactive: bool,
    id_prefix: &str,
    limitation: &str,
    show_legend: bool,
) -> AnyElement {
    if points.is_empty() {
        return div()
            .p_3()
            .text_xs()
            .text_color(foreground)
            .child("Run preview to draw this chart")
            .into_any_element();
    }
    let appear = !reduced_motion;
    let limitation_row = (!limitation.is_empty()).then(|| {
        div()
            .text_xs()
            .text_color(foreground)
            .child(limitation.to_string())
    });
    if mark == "pie" {
        let legend = slice_legend(&points, &colors, foreground);
        let prefix = id_prefix.to_string();
        let pie = PieChart::new(points)
            .id(SharedString::from(format!("{prefix}-pie")))
            .value(|point: &PlotPoint| point.y)
            .label(|point: &PlotPoint| point.x.clone().into())
            .color(move |point: &PlotPoint| colors[point.index % colors.len()])
            .name("value")
            .interactive(interactive)
            .appear(appear);
        return div()
            .size_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().flex_1().min_h(px(96.)).child(pie))
            .when(show_legend, |column| column.child(legend))
            .children(limitation_row)
            .into_any_element();
    }
    let right: Vec<PlotPoint> = points
        .iter()
        .filter(|point| point.axis == "right")
        .cloned()
        .collect();
    let points: Vec<PlotPoint> = points
        .into_iter()
        .filter(|point| point.axis != "right")
        .collect();
    if matches!(mark, "bar" | "histogram") {
        let names = series_names(&points);
        let legend = series_legend(&names, &colors, foreground);
        let names_for_fill = names.clone();
        let prefix = id_prefix.to_string();
        let band_total = {
            let mut seen: Vec<&str> = Vec::new();
            for point in &points {
                if !seen.contains(&point.x.as_str()) {
                    seen.push(point.x.as_str());
                }
            }
            seen.len()
        };
        let bars = BarChart::new(points)
            .id(SharedString::from(format!("{prefix}-bars")))
            .band(|point: &PlotPoint| point.x.clone())
            .value(|point: &PlotPoint| point.y)
            .value_axis(true)
            .value_tick_count(4)
            .value_tick_format(compact_number)
            // Many bins would print their labels on top of each other.
            .when(band_total > 8, |bars| bars.band_tick_count(6))
            .grid(true)
            .padding_inner(0.32)
            .corner_radii(Corners::all(px(3.0)))
            .name("value")
            .fill(move |point: &PlotPoint, _, _, _| {
                let index = names_for_fill
                    .iter()
                    .position(|name| name == &point.series)
                    .unwrap_or(0);
                colors[index % colors.len()]
            })
            .interactive(interactive)
            .appear(appear);
        return div()
            .size_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().flex_1().min_h(px(96.)).child(bars))
            .when(show_legend, |column| column.child(legend))
            .when(!right.is_empty(), |row| {
                row.child(
                    div()
                        .text_xs()
                        .text_color(foreground)
                        .child("GPUI Chart has one y axis. Right-axis series need a line mark, drawn in a second plot."),
                )
            })
            .when(!limitation.is_empty(), |row| {
                row.child(div().text_xs().text_color(foreground).child(limitation.to_string()))
            })
            .into_any_element();
    }
    let names = series_names(&points);
    let legend = series_legend(&names, &colors, foreground);
    let (min_y, max_y) = y_span(&points);
    let mut plot = div().relative().flex_1().min_h(px(96.));
    for (index, name) in names.iter().enumerate() {
        let rows: Vec<PlotPoint> = points
            .iter()
            .filter(|point| &point.series == name)
            .cloned()
            .collect();
        let color = colors[index % colors.len()];
        let prefix = id_prefix.to_string();
        let series_name = name.clone();
        let x_total = rows.len();
        let line = LineChart::new(rows)
            .id(SharedString::from(format!("{prefix}-line-{index}")))
            .x(|point: &PlotPoint| point.x.clone())
            .y(|point: &PlotPoint| point.y)
            .y_domain(min_y, max_y)
            .x_axis(true)
            .y_axis(true)
            .y_tick_count(4)
            .y_tick_format(compact_number)
            .when(x_total > 8, |line| line.x_tick_count(6))
            .grid(index == 0)
            // Straight segments: a smoothed curve invents values between
            // categories and overshoots the real points.
            .linear()
            .dot()
            .name(series_name.clone())
            .stroke(color)
            .tooltip_title(|point: &PlotPoint| point.x.clone().into())
            .tooltip_value(move |point: &PlotPoint, _| format!("{series_name} {}", point.y).into())
            .interactive(interactive && index + 1 == names.len())
            .appear(appear);
        plot = plot.child(div().absolute().size_full().child(line));
    }
    let right_names = series_names(&right);
    let right_legend = series_legend(&right_names, &colors, foreground);
    let (right_min, right_max) = if right.is_empty() {
        (0.0, 1.0)
    } else {
        y_span(&right)
    };
    let mut right_plot = div().relative().h(px(120.));
    for (index, name) in right_names.iter().enumerate() {
        let rows: Vec<PlotPoint> = right
            .iter()
            .filter(|point| &point.series == name)
            .cloned()
            .collect();
        let color = colors[(index + 2) % colors.len()];
        let prefix = id_prefix.to_string();
        let series_name = name.clone();
        let line = LineChart::new(rows)
            .id(SharedString::from(format!("{prefix}-right-{index}")))
            .x(|point: &PlotPoint| point.x.clone())
            .y(|point: &PlotPoint| point.y)
            .y_domain(right_min, right_max)
            .x_axis(true)
            .y_axis(true)
            .y_tick_count(3)
            .grid(index == 0)
            .dot()
            .name(series_name.clone())
            .stroke(color)
            .interactive(false)
            .appear(appear);
        right_plot = right_plot.child(div().absolute().size_full().child(line));
    }
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap_1()
        .child(plot)
        .when(show_legend, |column| column.child(legend))
        .when(!right.is_empty(), |column| {
            column
                .child(
                    div().text_xs().text_color(foreground).child(
                        "Right axis. GPUI Chart has one y axis, so this is a separate plot.",
                    ),
                )
                .child(right_plot)
                .child(right_legend)
        })
        .when(!limitation.is_empty(), |column| {
            column.child(
                div()
                    .text_xs()
                    .text_color(foreground)
                    .child(limitation.to_string()),
            )
        })
        .into_any_element()
}

fn series_names(points: &[PlotPoint]) -> Vec<String> {
    let mut names = Vec::new();
    for point in points {
        if !names.iter().any(|name| name == &point.series) {
            names.push(point.series.clone());
        }
    }
    names
}

/// Legend entries (text, color) for a chart's series, or pie slices.
/// The chart panel uses these to draw the freely placed legend.
pub fn legend_entries(mark: &str, points: &[PlotPoint], colors: &[Hsla; 5]) -> Vec<(String, Hsla)> {
    if mark == "pie" {
        return points
            .iter()
            .take(8)
            .map(|point| (point.x.clone(), colors[point.index % colors.len()]))
            .collect();
    }
    series_names(points)
        .iter()
        .enumerate()
        .map(|(index, name)| (name.clone(), colors[index % colors.len()]))
        .collect()
}

fn y_span(points: &[PlotPoint]) -> (f32, f32) {
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    for point in points {
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
    }
    if !min_y.is_finite() || (max_y - min_y).abs() < f32::EPSILON {
        (min_y - 1.0, max_y + 1.0)
    } else {
        (min_y, max_y)
    }
}

fn series_legend(names: &[String], colors: &[Hsla; 5], foreground: Hsla) -> gpui_kit::Div {
    let mut row = div().flex().flex_row().flex_wrap().gap_2().px_1();
    for (index, name) in names.iter().enumerate() {
        row = row.child(swatch(name, colors[index % colors.len()], foreground));
    }
    row
}

fn slice_legend(points: &[PlotPoint], colors: &[Hsla; 5], foreground: Hsla) -> gpui_kit::Div {
    let mut row = div().flex().flex_row().flex_wrap().gap_2().px_1();
    for point in points.iter().take(8) {
        row = row.child(swatch(
            &point.x,
            colors[point.index % colors.len()],
            foreground,
        ));
    }
    if points.len() > 8 {
        row = row.child(
            div()
                .text_xs()
                .text_color(foreground)
                .child(format!("+{}", points.len() - 8)),
        );
    }
    row
}

fn swatch(name: &str, color: Hsla, foreground: Hsla) -> gpui_kit::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .child(div().size(px(8.)).rounded_full().bg(color))
        .child(
            div()
                .text_xs()
                .text_color(foreground)
                .child(name.to_string()),
        )
}

#[cfg(test)]
mod shape_tests {
    use super::*;

    #[test]
    fn ticks_are_short() {
        assert_eq!(compact_number(346114.0), "346k");
        assert_eq!(compact_number(230742.7), "231k");
        assert_eq!(compact_number(1_250_000.0), "1.25M");
        assert_eq!(compact_number(2.5), "2.5");
        assert_eq!(compact_number(0.0), "0");
        assert_eq!(compact_number(9999.0), "9999");
        assert_eq!(compact_number(-12_000.0), "-12k");
    }

    #[test]
    fn worker_bins_are_drawn_as_they_are() {
        let mut node = graph::Node::new("n1".to_string(), "chart", graph::Point::new(0.0, 0.0));
        node.params
            .insert("mark".into(), serde_json::json!("histogram"));
        node.params.insert("y".into(), serde_json::json!("miles"));
        let columns = vec!["bin".to_string(), "count".to_string()];
        let rows = vec![
            vec![serde_json::json!("0–5"), serde_json::json!(700_000)],
            vec![serde_json::json!("5–10"), serde_json::json!(273_573)],
        ];
        let (points, _) = points_for_node(&columns, &rows, &node).unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].x, "0–5");
        assert_eq!(points[1].y, 273_573.0);
    }

    fn point(x: &str, y: f32, series: &str) -> PlotPoint {
        PlotPoint {
            x: x.into(),
            y,
            series: series.into(),
            index: 0,
            axis: "left".into(),
        }
    }

    #[test]
    fn bars_on_one_x_are_summed_per_series() {
        let points = vec![
            point("Jan", 1.0, "N"),
            point("Jan", 2.0, "N"),
            point("Jan", 5.0, "S"),
            point("Feb", 4.0, "N"),
        ];
        let (out, note) = shape_for_mark(points, "bar", 10);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].y, 3.0);
        assert_eq!(out[1].series, "S");
        assert!(note.is_some());
        let (scatter, none) = shape_for_mark(
            vec![point("a", 1.0, "s"), point("a", 2.0, "s")],
            "scatter",
            10,
        );
        assert_eq!(scatter.len(), 2);
        assert!(none.is_none());
    }

    #[test]
    fn a_histogram_counts_values_in_equal_ranges() {
        let points: Vec<PlotPoint> = [0.0, 1.0, 2.0, 3.0, 9.0, 10.0]
            .iter()
            .map(|y| point("row", *y, "v"))
            .collect();
        let (out, _) = shape_for_mark(points, "histogram", 2);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].x, "0–5");
        assert_eq!(out[0].y, 4.0);
        assert_eq!(out[1].y, 2.0);
        let (flat, _) = shape_for_mark(
            vec![point("r", 3.0, "v"), point("r", 3.0, "v")],
            "histogram",
            5,
        );
        assert_eq!(flat.len(), 1);
        assert_eq!(flat[0].y, 2.0);
    }
}
