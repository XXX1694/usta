use super::scale::{Scale, exact};
use super::{
    AIR, Keys, PLOT, Plot, ROW, Tongue, bar_ink, below, dates, foot, hairline, head, numbers,
    reach, reading, tick_room,
};
use crate::figure::{Align, Face, Figure, Ink, Part, Reading, Shape, Side, Stop};
use crate::model::{Chart, Form};
use crate::ruler::Ruler;
use crate::shape::{Area, Point};

const THICK: f32 = 24.0;
const GAP: f32 = 2.0;
const FILLED: f32 = 0.68;
const TOLD: usize = 14;

pub(super) fn is_cramped(chart: &Chart, room: f32, ruler: &dyn Ruler) -> bool {
    let count = chart.count();
    if count < 3 || dates::places(&chart.labels).is_some() {
        return false;
    }
    let band = (room - 40.0) / count as f32;
    let widest = (0..count)
        .map(|ix| ruler.width(&chart.label(ix), Face::Figure))
        .fold(0.0, f32::max);
    widest + 8.0 > band
}

pub(super) fn stacks(chart: &Chart, place: usize) -> Vec<(usize, f64, f64)> {
    let (mut up, mut down) = (0.0, 0.0);
    let mut found = Vec::new();
    for (ix, series) in chart.series.iter().enumerate() {
        let value = series.values.get(place).copied().flatten().unwrap_or(0.0);
        if value == 0.0 || !value.is_finite() {
            continue;
        }
        let base = if value > 0.0 { &mut up } else { &mut down };
        found.push((ix, *base, *base + value));
        *base += value;
    }
    found
}

pub(super) fn total(chart: &Chart, place: usize) -> f64 {
    chart
        .series
        .iter()
        .filter_map(|series| series.values.get(place).copied().flatten())
        .sum()
}

pub(super) fn whole_reach(chart: &Chart) -> (f64, f64) {
    let limits = chart.limits.iter().map(|limit| limit.value);
    if chart.form != Form::Stacked {
        return reach(numbers(chart).chain(limits).chain([0.0]));
    }
    let ends = (0..chart.count()).flat_map(|place| {
        stacks(chart, place)
            .into_iter()
            .flat_map(|(_, from, to)| [from, to])
            .collect::<Vec<f64>>()
    });
    reach(ends.chain(limits).chain([0.0]))
}

pub(super) fn figure(chart: &Chart, tongue: Tongue, room: f32, ruler: &dyn Ruler) -> Figure {
    let mut figure = Figure {
        width: room,
        ..Figure::default()
    };
    let is_stacked = chart.form == Form::Stacked;
    let top = head(&mut figure, chart, ruler, Keys::Blocks);
    let (low, high) = whole_reach(chart);
    let scale = Scale::over(low, high, 4, true);
    let count = chart.count().max(1);
    let is_told = count <= TOLD
        && (is_stacked || chart.series.len() == 1)
        && fits(chart, room / count as f32, ruler);
    let left = if is_told {
        0.0
    } else {
        tick_room(&scale, &chart.y.unit, ruler)
    };
    let lift = if is_told { ROW } else { 0.0 };
    let sink = if is_told && low < 0.0 { ROW } else { 0.0 };
    let plot = Plot {
        area: Area::new(left, top + lift, room - left, PLOT - lift - sink),
        scale: if is_told && high > low {
            Scale { low, high, ..scale }
        } else {
            scale
        },
    };
    if is_told {
        let y = plot.y(0.0).round();
        let ends = (Point::new(0.0, y), Point::new(room, y));
        figure.put(Part::Plain, hairline(ends.0, ends.1, Ink::Edge));
    } else {
        plot.grid(&mut figure, &chart.y.unit);
    }
    let band = plot.area.width / count as f32;
    for place in 0..count {
        let middle = plot.area.x + band * (place as f32 + 0.5);
        if is_stacked {
            pile(&mut figure, chart, &plot, (place, middle, band));
        } else {
            stand(&mut figure, chart, &plot, (place, middle, band));
        }
        if is_told {
            tell(&mut figure, chart, &plot, place, middle);
        }
    }
    plot.limits(&mut figure, chart, ruler);
    let centres: Vec<f32> = (0..count)
        .map(|ix| plot.area.x + band * (ix as f32 + 0.5))
        .collect();
    let labels: Vec<String> = (0..count).map(|ix| chart.label(ix)).collect();
    let labels = dates::shortened(&labels, tongue);
    for (place, middle) in centres.iter().enumerate() {
        let at = (place, *middle, band);
        stop(&mut figure, chart, &plot, at, &labels[place]);
    }
    let bottom = plot.area.bottom() + sink + 6.0;
    below(&mut figure, &labels, &centres, bottom + ROW / 2.0, ruler);
    figure.height = foot(&mut figure, chart, bottom + ROW, room);
    figure
}

fn fits(chart: &Chart, band: f32, ruler: &dyn Ruler) -> bool {
    (0..chart.count()).all(|place| {
        let text = exact(total(chart, place), &chart.y.unit);
        ruler.width(&text, Face::Figure) + 4.0 <= band
    })
}

fn upright(plot: &Plot, middle: f32, thick: f32, (from, to): (f64, f64)) -> (Area, Side) {
    let (base, tip) = (plot.y(from), plot.y(to));
    let end = if to >= from { Side::Top } else { Side::Bottom };
    let area = Area::new(
        (middle - thick / 2.0).round(),
        base.min(tip),
        thick,
        (base - tip).abs().max(1.0),
    );
    (area, end)
}

fn stand(
    figure: &mut Figure,
    chart: &Chart,
    plot: &Plot,
    (place, middle, band): (usize, f32, f32),
) {
    let many = chart.series.len().max(1) as f32;
    let gap = if band > 12.0 { GAP } else { 0.5 };
    let thick = ((band * FILLED - gap * (many - 1.0)) / many)
        .clamp(1.0, THICK)
        .floor()
        .max(1.0);
    let whole = thick * many + gap * (many - 1.0);
    for (ix, series) in chart.series.iter().enumerate() {
        let Some(value) = series.values.get(place).copied().flatten() else {
            continue;
        };
        let x = middle - whole / 2.0 + (thick + gap) * ix as f32 + thick / 2.0;
        let (area, end) = upright(plot, x, thick, (0.0, value));
        let ink = bar_ink(chart, ix, place);
        figure.put(Part::Series(ix), Shape::Bar { area, end, ink });
    }
}

fn pile(figure: &mut Figure, chart: &Chart, plot: &Plot, (place, middle, band): (usize, f32, f32)) {
    let thick = (band * FILLED).clamp(1.0, THICK + 6.0).floor().max(1.0);
    let parts = stacks(chart, place);
    for (at, (ix, from, to)) in parts.iter().enumerate() {
        let (mut area, mut end) = upright(plot, middle, thick, (*from, *to));
        let goes_on = parts[at + 1..]
            .iter()
            .any(|(_, _, next)| (*next > 0.0) == (*to > 0.0));
        if goes_on {
            let gap = GAP.min(area.height / 2.0);
            if *to > 0.0 {
                area.y += gap;
            }
            area.height -= gap;
            end = Side::Every;
        }
        let ink = bar_ink(chart, *ix, place);
        figure.put(Part::Series(*ix), Shape::Bar { area, end, ink });
    }
}

fn tell(figure: &mut Figure, chart: &Chart, plot: &Plot, place: usize, middle: f32) {
    let has_any = chart
        .series
        .iter()
        .any(|series| series.values.get(place).copied().flatten().is_some());
    if !has_any {
        return;
    }
    let value = total(chart, place);
    let edge = if chart.form == Form::Stacked {
        let ends = stacks(chart, place).into_iter().map(|(_, _, to)| to);
        ends.fold(0.0, f64::max)
    } else {
        value
    };
    let y = if edge >= 0.0 {
        plot.y(edge) - ROW / 2.0 - 1.0
    } else {
        plot.y(edge) + ROW / 2.0 + 1.0
    };
    let text = exact(value, &chart.y.unit);
    let at = Point::new(middle, y);
    figure.write(
        Part::Plain,
        at,
        &text,
        Face::Figure,
        Ink::Text,
        Align::Middle,
    );
}

fn stop(
    figure: &mut Figure,
    chart: &Chart,
    plot: &Plot,
    (place, middle, band): (usize, f32, f32),
    label: &str,
) {
    let mut readings: Vec<Reading> = (0..chart.series.len())
        .filter_map(|ix| reading(chart, ix, place, bar_ink(chart, ix, place)))
        .collect();
    if readings.is_empty() {
        return;
    }
    if chart.form == Form::Stacked && readings.len() > 1 {
        readings.push(Reading {
            ink: None,
            name: "Σ".to_owned(),
            value: exact(total(chart, place), &chart.y.unit),
        });
    }
    let area = Area::new(
        middle - band / 2.0,
        plot.area.y - AIR,
        band,
        plot.area.height + AIR,
    );
    figure.stops.push(Stop {
        area,
        at: Point::new(middle, plot.area.y),
        line: None,
        dots: Vec::new(),
        title: label.to_owned(),
        readings,
    });
}
