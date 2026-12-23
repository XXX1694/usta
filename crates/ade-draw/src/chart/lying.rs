use super::bars::{stacks, total, whole_reach};
use super::scale::{Scale, exact};
use super::{AIR, Keys, ROW, bar_ink, head, reading};
use crate::figure::{Align, Face, Figure, Ink, Part, Reading, Shape, Side, Stop};
use crate::model::{Chart, Form};
use crate::ruler::{Ruler, fitted};
use crate::shape::{Area, Point};

const ALONE: f32 = 16.0;
const GROUPED: f32 = 11.0;
const GAP: f32 = 2.0;
const APART: f32 = 12.0;
const NAMES: f32 = 0.38;

pub(super) fn figure(chart: &Chart, room: f32, ruler: &dyn Ruler) -> Figure {
    let mut figure = Figure {
        width: room,
        ..Figure::default()
    };
    let is_stacked = chart.form == Form::Stacked;
    let mut y = head(&mut figure, chart, ruler, Keys::Blocks);
    let count = chart.count();
    let names: Vec<String> = (0..count)
        .map(|ix| fitted(&chart.label(ix), Face::Note, room * NAMES, ruler))
        .collect();
    let widest = |texts: &[String], face: Face| {
        let wide = texts.iter().map(|text| ruler.width(text, face));
        wide.fold(0.0, f32::max).ceil()
    };
    let told: Vec<String> = (0..count)
        .flat_map(|place| values(chart, place))
        .map(|(_, value)| exact(value, &chart.y.unit))
        .collect();
    let left = widest(&names, Face::Note) + APART;
    let right = widest(&told, Face::Figure) + AIR;
    let (low, high) = whole_reach(chart);
    let scale = Scale {
        low,
        high: if high > low { high } else { low + 1.0 },
        step: 1.0,
    };
    let before = if low < 0.0 { right } else { 0.0 };
    let track = room - left - right - before;
    let x_of = |value: f64| left + before + scale.share(value).clamp(0.0, 1.0) * track;
    let lanes = if is_stacked {
        1
    } else {
        chart.series.len().max(1)
    };
    let thick = if lanes > 1 { GROUPED } else { ALONE };
    let tall = thick * lanes as f32 + GAP * (lanes as f32 - 1.0);
    for (place, name) in names.iter().enumerate() {
        let middle = y + tall / 2.0;
        let is_marked = bar_ink(chart, 0, place) == Ink::Accent;
        let ink = if is_marked { Ink::Text } else { Ink::Quiet };
        let at = Point::new(left - APART, middle);
        figure.write(Part::Plain, at, name, Face::Note, ink, Align::End);
        let lying = |y: f32, thick: f32, from: f64, to: f64| {
            let (one, other) = (x_of(from), x_of(to));
            Area::new(one.min(other), y, (one - other).abs().max(1.0), thick)
        };
        if is_stacked {
            let parts = stacks(chart, place);
            for (at, (ix, from, to)) in parts.iter().enumerate() {
                let is_last = at + 1 == parts.len();
                let mut area = lying(y, thick, *from, *to);
                if !is_last {
                    area.width = (area.width - GAP).max(0.5);
                }
                let end = if is_last { Side::Right } else { Side::Every };
                let ink = bar_ink(chart, *ix, place);
                figure.put(Part::Series(*ix), Shape::Bar { area, end, ink });
            }
        }
        for (row, (ix, value)) in values(chart, place).into_iter().enumerate() {
            let own = if is_stacked {
                y
            } else {
                y + (thick + GAP) * ix as f32
            };
            debug_assert!(row < count.max(lanes));
            if !is_stacked {
                let end = if value >= 0.0 {
                    Side::Right
                } else {
                    Side::Left
                };
                let area = lying(own, thick, 0.0, value);
                let ink = bar_ink(chart, ix, place);
                figure.put(Part::Series(ix), Shape::Bar { area, end, ink });
            }
            let text = exact(value, &chart.y.unit);
            let (x, align) = if value >= 0.0 {
                (x_of(value) + AIR - 2.0, Align::Start)
            } else {
                (x_of(value) - AIR + 2.0, Align::End)
            };
            let part = if is_stacked {
                Part::Plain
            } else {
                Part::Series(ix)
            };
            let at = Point::new(x, own + thick / 2.0);
            figure.write(part, at, &text, Face::Figure, Ink::Text, align);
        }
        let readings: Vec<Reading> = (0..chart.series.len())
            .filter_map(|ix| reading(chart, ix, place, bar_ink(chart, ix, place)))
            .collect();
        if chart.series.len() > 1 && !readings.is_empty() {
            figure.stops.push(Stop {
                area: Area::new(0.0, y - APART / 2.0, room, tall + APART),
                at: Point::new(x_of(total(chart, place).max(0.0)).min(room - 1.0), y),
                line: None,
                dots: Vec::new(),
                title: chart.label(place),
                readings,
            });
        }
        y += tall + APART;
    }
    figure.height = (y - APART).max(ROW);
    figure
}

fn values(chart: &Chart, place: usize) -> Vec<(usize, f64)> {
    if chart.form == Form::Stacked {
        return vec![(0, total(chart, place))];
    }
    chart
        .series
        .iter()
        .enumerate()
        .filter_map(|(ix, series)| Some((ix, series.values.get(place).copied().flatten()?)))
        .collect()
}
