use super::scale::exact;
use super::{ROW, bar_ink, block, caption};
use crate::figure::{Align, Face, Figure, Ink, Part, Reading, Shape, Side, Stop};
use crate::model::{Axis, Chart, Form, Series};
use crate::ruler::{Ruler, fitted};
use crate::shape::{Area, Point};

const TALL: f32 = 28.0;
const GAP: f32 = 2.0;
const LINE: f32 = 22.0;
const KEY: f32 = 9.0;

fn parts(chart: &Chart) -> Vec<(String, f64)> {
    if chart.series.len() > 1 && chart.series.iter().all(|series| series.values.len() == 1) {
        return chart
            .series
            .iter()
            .filter_map(|series| Some((series.name.clone(), series.values[0]?)))
            .collect();
    }
    let Some(series) = chart.series.first() else {
        return Vec::new();
    };
    series
        .values
        .iter()
        .enumerate()
        .filter_map(|(ix, value)| Some((chart.label(ix), (*value)?)))
        .collect()
}

pub(super) fn adds_up(chart: &Chart) -> bool {
    let parts = parts(chart);
    parts.len() > 1
        && parts.iter().all(|(_, value)| *value >= 0.0)
        && parts.iter().map(|(_, value)| value).sum::<f64>() > 0.0
}

pub(super) fn ranked(chart: &Chart) -> Chart {
    let mut parts = parts(chart);
    parts.sort_by(|one, other| other.1.total_cmp(&one.1));
    Chart {
        form: Form::Bar,
        lying: Some(true),
        labels: parts.iter().map(|(name, _)| name.clone()).collect(),
        series: vec![Series {
            name: String::new(),
            values: parts.iter().map(|(_, value)| Some(*value)).collect(),
            at: Vec::new(),
        }],
        x: Axis::default(),
        ..chart.clone()
    }
}

fn ink(chart: &Chart, ix: usize, parts: &Chart) -> Ink {
    if chart.matters.is_some() {
        return bar_ink(parts, 0, ix);
    }
    Ink::Series(u8::try_from(ix).unwrap_or(4).min(4))
}

pub(super) fn figure(chart: &Chart, room: f32, ruler: &dyn Ruler) -> Figure {
    let flat = Chart {
        labels: parts(chart).into_iter().map(|(name, _)| name).collect(),
        series: vec![Series {
            values: parts(chart)
                .into_iter()
                .map(|(_, value)| Some(value))
                .collect(),
            ..Series::default()
        }],
        ..chart.clone()
    };
    let parts = parts(chart);
    let whole: f64 = parts.iter().map(|(_, value)| value).sum();
    let mut figure = Figure {
        width: room,
        ..Figure::default()
    };
    let mut y = 0.0;
    let caption = caption(chart);
    if !caption.is_empty() {
        let text = fitted(&caption, Face::Note, room, ruler);
        let at = Point::new(0.0, ROW / 2.0);
        figure.write(Part::Plain, at, &text, Face::Note, Ink::Quiet, Align::Start);
        y += ROW + 8.0;
    }
    let shares = percents(&parts, whole);
    let shown = parts.iter().filter(|(_, value)| *value > 0.0).count();
    let track = room - GAP * (shown.max(1) - 1) as f32;
    let mut x = 0.0;
    for (ix, (name, value)) in parts.iter().enumerate() {
        if *value <= 0.0 {
            continue;
        }
        let part = Part::Series(ix);
        let wide = (value / whole) as f32 * track;
        let area = Area::new(x, y, wide.max(1.0), TALL);
        let own = ink(chart, ix, &flat);
        figure.put(
            part,
            Shape::Bar {
                area,
                end: Side::Every,
                ink: own,
            },
        );
        if ruler.width(&shares[ix], Face::Figure) + 16.0 <= wide {
            let at = Point::new(x + 8.0, y + TALL / 2.0);
            figure.write(
                part,
                at,
                &shares[ix],
                Face::Figure,
                Ink::Ground,
                Align::Start,
            );
        }
        figure.stops.push(Stop {
            area,
            at: Point::new(x + wide / 2.0, y),
            line: None,
            dots: Vec::new(),
            title: name.clone(),
            readings: vec![Reading {
                ink: Some(own),
                name: shares[ix].clone(),
                value: exact(*value, &chart.y.unit),
            }],
        });
        x += wide + GAP;
    }
    y += TALL + 12.0;
    let amounts: Vec<String> = parts
        .iter()
        .map(|(_, value)| exact(*value, &chart.y.unit))
        .collect();
    let widest = |texts: &[String]| {
        let wide = texts.iter().map(|text| ruler.width(text, Face::Figure));
        wide.fold(0.0, f32::max).ceil()
    };
    let names: Vec<String> = parts
        .iter()
        .map(|(name, _)| fitted(name, Face::Note, room * 0.55, ruler))
        .collect();
    let amount = KEY + 8.0 + widest(&names) + 24.0 + widest(&amounts);
    let share = amount + 20.0 + widest(&shares);
    for ix in 0..parts.len() {
        let part = Part::Series(ix);
        let middle = y + LINE / 2.0;
        let key = Area::new(0.0, middle - KEY / 2.0, KEY, KEY);
        figure.put(part, block(key, ink(chart, ix, &flat)));
        let mut write = |x: f32, text: &str, face: Face, ink: Ink, align: Align| {
            figure.write(part, Point::new(x, middle), text, face, ink, align);
        };
        write(KEY + 8.0, &names[ix], Face::Note, Ink::Text, Align::Start);
        write(amount, &amounts[ix], Face::Figure, Ink::Quiet, Align::End);
        if chart.y.unit != "%" {
            write(share, &shares[ix], Face::Figure, Ink::Quiet, Align::End);
        }
        y += LINE;
    }
    figure.height = y;
    figure
}

fn percents(parts: &[(String, f64)], whole: f64) -> Vec<String> {
    parts
        .iter()
        .map(|(_, value)| {
            let share = value / whole * 100.0;
            if share > 0.0 && share < 1.0 {
                "<1%".to_owned()
            } else {
                format!("{}%", share.round())
            }
        })
        .collect()
}
