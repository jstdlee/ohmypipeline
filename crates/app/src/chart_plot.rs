//! A chart feature drawn with GPUI Kit Plot. Cards and wires are not plotted.

use canvas::PlotPoint;
use gpui_kit::base::plot::scale::{Scale, ScaleBand, ScaleLinear};
use gpui_kit::base::plot::shape::{Arc, Area, Bar, Line, Pie};
use gpui_kit::base::plot::{Plot, PlotElement};
use gpui_kit::{App, Bounds, ElementId, Hsla, IntoElement, Pixels, Window, point, px};

pub struct FeaturePlot {
    pub mark: String,
    pub data: Vec<PlotPoint>,
    pub color: Hsla,
    pub reduced_motion: bool,
}

impl FeaturePlot {
    fn numbers(&self) -> Vec<(f32, f32)> {
        numeric_xy(&self.data)
    }
}

/// x and y as numbers. x is the x column when every x parses as a number,
/// sorted so a line or an area runs left to right; otherwise the row order.
pub fn numeric_xy(points: &[PlotPoint]) -> Vec<(f32, f32)> {
    let parsed: Option<Vec<f32>> = points
        .iter()
        .map(|point| point.x.trim().parse::<f32>().ok().filter(|x| x.is_finite()))
        .collect();
    let mut rows: Vec<(f32, f32)> = match parsed {
        Some(xs) if !xs.is_empty() => xs.into_iter().zip(points.iter().map(|p| p.y)).collect(),
        _ => points
            .iter()
            .enumerate()
            .map(|(index, point)| (index as f32, point.y))
            .collect(),
    };
    rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    rows
}

/// The x and y ranges to draw. y always includes zero, so a bar or an area
/// has a baseline, and it goes below zero when a value does.
pub fn domains(rows: &[(f32, f32)]) -> ((f32, f32), (f32, f32)) {
    let min_x = rows.iter().map(|row| row.0).fold(f32::INFINITY, f32::min);
    let max_x = rows
        .iter()
        .map(|row| row.0)
        .fold(f32::NEG_INFINITY, f32::max);
    let min_y = rows.iter().map(|row| row.1).fold(0.0_f32, f32::min);
    let max_y = rows.iter().map(|row| row.1).fold(0.0_f32, f32::max);
    let x = if min_x.is_finite() && max_x > min_x {
        (min_x, max_x)
    } else {
        (min_x.min(0.0), min_x.max(0.0) + 1.0)
    };
    let y = if max_y > min_y {
        (min_y, max_y)
    } else {
        (min_y, min_y + 1.0)
    };
    (x, y)
}

impl Plot for FeaturePlot {
    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name("feature-plot".into()))
    }

    fn appear_generation(&self) -> Option<u64> {
        if self.reduced_motion { None } else { Some(1) }
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let width = bounds.size.width.as_f32().max(1.0);
        let height = bounds.size.height.as_f32().max(1.0);
        let color = self.color;
        match self.mark.as_str() {
            "bar" | "histogram" => {
                let labels: Vec<String> = self.data.iter().map(|point| point.x.clone()).collect();
                let max = self
                    .data
                    .iter()
                    .map(|datum| datum.y)
                    .fold(0.0_f32, f32::max)
                    .max(1.0);
                let x = ScaleBand::new(labels.clone(), [0.0, width]).padding_inner(0.15);
                let y = ScaleLinear::new([0.0, max], [height, 8.0]);
                let baseline = y.tick(&0.0).unwrap_or(height);
                let band = x.band_width().max(1.0);
                let rows = self.data.clone();
                Bar::new()
                    .data(rows)
                    .band_width(band)
                    .cross(move |point: &PlotPoint| x.tick(&point.x))
                    .base(move |_| baseline)
                    .value(move |point: &PlotPoint| y.tick(&point.y))
                    .fill(move |_, _, _| color)
                    .paint(&bounds, window, cx);
            }
            "area" => {
                let rows = self.numbers();
                let ((x0, x1), (y0, y1)) = domains(&rows);
                let x = ScaleLinear::new([x0, x1], [0.0, width]);
                let y = ScaleLinear::new([y0, y1], [height, 8.0]);
                let baseline = y.tick(&0.0).unwrap_or(height);
                Area::new()
                    .data(rows)
                    .x(move |row: &(f32, f32)| x.tick(&row.0))
                    .y0(baseline)
                    .y1(move |row: &(f32, f32)| y.tick(&row.1))
                    .fill(color.opacity(0.28))
                    .stroke(color)
                    .paint(&bounds, window);
            }
            "pie" => {
                let rows = self.data.clone();
                let pie = Pie::new().value(|point: &PlotPoint| Some(point.y));
                let arcs = pie.arcs(&rows);
                let radius = width.min(height) * 0.38;
                let arc = Arc::new().inner_radius(radius * 0.45).outer_radius(radius);
                for (index, arc_data) in arcs.iter().enumerate() {
                    let shade = if index % 2 == 0 {
                        color
                    } else {
                        color.opacity(0.55)
                    };
                    arc.paint(arc_data, shade, &bounds, window);
                }
            }
            "scatter" => {
                let rows = self.numbers();
                let ((x0, x1), (y0, y1)) = domains(&rows);
                let x = ScaleLinear::new([x0, x1], [0.0, width]);
                let y = ScaleLinear::new([y0, y1], [height, 8.0]);
                Line::new()
                    .data(rows)
                    .x(move |row: &(f32, f32)| x.tick(&row.0))
                    .y(move |row: &(f32, f32)| y.tick(&row.1))
                    .stroke(color.opacity(0.0))
                    .dot()
                    .dot_size(px(4.0))
                    .paint(&bounds, window);
            }
            _ => {
                let rows = self.numbers();
                let ((x0, x1), (y0, y1)) = domains(&rows);
                let x = ScaleLinear::new([x0, x1], [0.0, width]);
                let y = ScaleLinear::new([y0, y1], [height, 8.0]);
                let _ = point(px(0.0), px(0.0));
                Line::new()
                    .data(rows)
                    .x(move |row: &(f32, f32)| x.tick(&row.0))
                    .y(move |row: &(f32, f32)| y.tick(&row.1))
                    .stroke(color)
                    .stroke_width(px(1.75))
                    .paint(&bounds, window);
            }
        }
    }
}

impl IntoElement for FeaturePlot {
    type Element = PlotElement<Self>;

    fn into_element(self) -> Self::Element {
        PlotElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: &str, y: f32) -> PlotPoint {
        PlotPoint {
            x: x.into(),
            y,
            series: "s".into(),
            index: 0,
            axis: "left".into(),
        }
    }

    #[test]
    fn numeric_x_is_used_and_sorted() {
        let rows = numeric_xy(&[point("10", 1.0), point("2", 5.0)]);
        assert_eq!(rows, vec![(2.0, 5.0), (10.0, 1.0)]);
        let labels = numeric_xy(&[point("East", 1.0), point("2", 5.0)]);
        assert_eq!(labels, vec![(0.0, 1.0), (1.0, 5.0)]);
    }

    #[test]
    fn negative_values_widen_the_y_domain() {
        let ((x0, x1), (y0, y1)) = domains(&[(0.0, -3.0), (4.0, 2.0)]);
        assert_eq!((x0, x1), (0.0, 4.0));
        assert_eq!((y0, y1), (-3.0, 2.0));
    }
}
