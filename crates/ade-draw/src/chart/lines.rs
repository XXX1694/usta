use super::scale::{Scale, exact};
use super::{
    AIR, Keys, PLOT, Plot, ROW, SPOT as DOT, Tongue, below, dates, foot, head, numbers, reach,
    reading, series_ink, series_name, spot, stroke, tick_room,
};
use crate::figure::{Align, Face, Figure, Ink, Part, Reading, Shape, Stop};
use crate::model::{Chart, Form};
use crate::ruler::{Ruler, fitted};
use crate::shape::{Area, Point};

const NAMED: usize = 4;
const WASH: f32 = 0.12;
const FLAT: f64 = 0.45;
const TARGET: f32 = 24.0;

struct Ends {
    names: Vec<(usize, String, String)>,
    room: f32,
}

pub(super) fn figure(chart: &Chart, tongue: Tongue, room: f32, ruler: &dyn Ruler) -> Figure {
    let is_scatter = chart.form == Form::Scatter;
    let mut figure = Figure {
        width: room,
        ..Figure::default()
    };
    let named_at_ends = !is_scatter && chart.series.len() <= NAMED;
    let keys = match (is_scatter, named_at_ends) {
        (true, _) => Keys::Dots,
        (false, true) => Keys::Hidden,
        (false, false) => Keys::Lines,
    };
    let top = head(&mut figure, chart, ruler, keys);
    let (low, high) = reach(numbers(chart).chain(chart.limits.iter().map(|limit| limit.value)));
    let from_zero = chart.form == Form::Area || low < 0.0 || (high - low) > high * FLAT;
    let scale = Scale::over(low, high, 4, from_zero);
    let left = tick_room(&scale, &chart.y.unit, ruler);
    let ends = if named_at_ends {
        ends(chart, room, ruler)
    } else {
        Ends {
            names: Vec::new(),
            room: DOT + 2.0,
        }
    };
    let plot = Plot {
        area: Area::new(left, top, room - left - ends.room, PLOT),
        scale,
    };
    plot.grid(&mut figure, &chart.y.unit);
    plot.limits(&mut figure, chart, ruler);
    let bottom = plot.area.bottom() + 6.0;
    if is_scatter {
        scatter(&mut figure, chart, &plot, ruler);
    } else {
        let places = places(chart, &plot);
        for ix in 0..chart.series.len() {
            line(&mut figure, chart, &plot, &places, ix);
        }
        tell_ends(&mut figure, chart, &plot, &places, &ends);
        let labels: Vec<String> = (0..chart.count()).map(|ix| chart.label(ix)).collect();
        let labels = dates::shortened(&labels, tongue);
        below(&mut figure, &labels, &places, bottom + ROW / 2.0, ruler);
        stops(&mut figure, chart, &plot, &places, &labels);
    }
    figure.height = foot(&mut figure, chart, bottom + ROW, plot.area.right());
    figure
}

fn places(chart: &Chart, plot: &Plot) -> Vec<f32> {
    let labels: Vec<String> = (0..chart.count()).map(|ix| chart.label(ix)).collect();
    let area = plot.area;
    if let Some(found) = dates::places(&labels) {
        let (first, last) = (found[0], found[found.len() - 1]);
        let share = |at: f64| ((at - first) / (last - first)) as f32;
        return found
            .iter()
            .map(|at| area.x + share(*at) * area.width)
            .collect();
    }
    let count = labels.len();
    (0..count)
        .map(|ix| {
            if count < 2 {
                area.centre().x
            } else {
                area.x + area.width * ix as f32 / (count - 1) as f32
            }
        })
        .collect()
}

fn ends(chart: &Chart, room: f32, ruler: &dyn Ruler) -> Ends {
    let mut names = Vec::new();
    let mut widest = 0.0f32;
    for (ix, series) in chart.series.iter().enumerate() {
        let Some(last) = series.values.iter().rev().find_map(|value| *value) else {
            continue;
        };
        let value = exact(last, &chart.y.unit);
        let name = if chart.series.len() > 1 {
            fitted(&series_name(chart, ix), Face::Note, room * 0.2, ruler)
        } else {
            String::new()
        };
        let gap = if name.is_empty() { 0.0 } else { AIR };
        let wide = ruler.width(&name, Face::Note) + gap + ruler.width(&value, Face::Figure);
        widest = widest.max(wide);
        names.push((ix, name, value));
    }
    Ends {
        names,
        room: widest.ceil() + DOT + AIR + if chart.series.len() > 1 { 10.0 } else { 0.0 },
    }
}

fn line(figure: &mut Figure, chart: &Chart, plot: &Plot, places: &[f32], ix: usize) {
    let part = Part::Series(ix);
    let ink = series_ink(chart, ix, Ink::Accent);
    let values = &chart.series[ix].values;
    let mut runs: Vec<Vec<Point>> = vec![Vec::new()];
    for (place, value) in values.iter().enumerate() {
        match value.filter(|value| value.is_finite()) {
            Some(value) => {
                let at = Point::new(places[place], plot.y(value));
                if let Some(run) = runs.last_mut() {
                    run.push(at);
                }
            }
            None => runs.push(Vec::new()),
        }
    }
    runs.retain(|run| !run.is_empty());
    let base = plot.y(plot.scale.low.max(0.0));
    for run in &runs {
        if chart.form == Form::Area && run.len() > 1 {
            let mut points = run.clone();
            points.push(Point::new(run[run.len() - 1].x, base));
            points.push(Point::new(run[0].x, base));
            figure.put(
                part,
                Shape::Fill {
                    points,
                    ink,
                    strength: WASH,
                },
            );
        }
        if run.len() == 1 {
            figure.put(part, dot(run[0], ink));
        } else {
            figure.put(part, stroke(run.clone(), ink));
        }
    }
    if let Some(end) = runs.last().and_then(|run| run.last()) {
        figure.put(part, dot(*end, ink));
    }
}

fn dot(at: Point, ink: Ink) -> Shape {
    Shape::Dot {
        at,
        radius: DOT,
        ink,
        ring: None,
    }
}

fn tell_ends(figure: &mut Figure, chart: &Chart, plot: &Plot, places: &[f32], ends: &Ends) {
    let mut told: Vec<(usize, f32, f32)> = ends
        .names
        .iter()
        .enumerate()
        .filter_map(|(row, (ix, _, _))| {
            let values = &chart.series[*ix].values;
            let place = values.iter().rposition(Option::is_some)?;
            let y = plot.y(values[place]?);
            Some((row, places[place], y))
        })
        .collect();
    told.sort_by(|one, other| one.2.total_cmp(&other.2));
    let mut rows: Vec<f32> = told.iter().map(|(_, _, y)| *y).collect();
    for ix in 1..rows.len() {
        rows[ix] = rows[ix].max(rows[ix - 1] + ROW + 1.0);
    }
    let over = rows
        .last()
        .map_or(0.0, |last| last - plot.area.bottom())
        .max(0.0);
    rows.iter_mut().for_each(|row| *row -= over);
    for ix in (1..rows.len()).rev() {
        rows[ix - 1] = rows[ix - 1].min(rows[ix] - ROW - 1.0);
    }
    let several = chart.series.len() > 1;
    let x = plot.area.right() + DOT + AIR + if several { 10.0 } else { -2.0 };
    for ((row, end, y), text_y) in told.iter().zip(rows) {
        let (ix, name, value) = &ends.names[*row];
        let part = Part::Series(*ix);
        if (text_y - y).abs() > 2.0 || (several && x - end > 40.0) {
            figure.put(
                part,
                Shape::Line {
                    points: vec![Point::new(end + DOT + 3.0, *y), Point::new(x - 4.0, text_y)],
                    radius: 0.0,
                    ink: Ink::Edge,
                    width: 1.0,
                    dashed: false,
                    gap: None,
                },
            );
        }
        if name.is_empty() {
            figure.write(
                part,
                Point::new(x, text_y),
                value,
                Face::Figure,
                Ink::Text,
                Align::Start,
            );
            continue;
        }
        figure.write(
            part,
            Point::new(x, text_y),
            name,
            Face::Note,
            Ink::Text,
            Align::Start,
        );
        let edge = Point::new(figure.width, text_y);
        figure.write(part, edge, value, Face::Figure, Ink::Quiet, Align::End);
    }
}

fn stops(figure: &mut Figure, chart: &Chart, plot: &Plot, places: &[f32], labels: &[String]) {
    let area = plot.area;
    for (ix, x) in places.iter().enumerate() {
        let before = ix
            .checked_sub(1)
            .map_or(area.x - 10.0, |at| (places[at] + x) / 2.0);
        let after = places
            .get(ix + 1)
            .map_or(area.right() + 10.0, |next| (next + x) / 2.0);
        let mut dots = Vec::new();
        let mut readings = Vec::new();
        for series in 0..chart.series.len() {
            let ink = series_ink(chart, series, Ink::Accent);
            if let Some(told) = reading(chart, series, ix, ink) {
                readings.push(told);
            }
            let value = chart.series[series].values.get(ix).copied().flatten();
            dots.extend(value.map(|value| (Point::new(*x, plot.y(value)), ink)));
        }
        if readings.is_empty() {
            continue;
        }
        figure.stops.push(Stop {
            area: Area::new(before, area.y, after - before, area.height),
            at: Point::new(*x, area.y),
            line: Some((Point::new(*x, area.y), Point::new(*x, area.bottom()))),
            dots,
            title: labels[ix].clone(),
            readings,
        });
    }
}

fn scatter(figure: &mut Figure, chart: &Chart, plot: &Plot, ruler: &dyn Ruler) {
    let across = chart
        .series
        .iter()
        .flat_map(|series| series.at.iter().copied());
    let (low, high) = reach(across.filter(|value| value.is_finite()));
    let from_zero = low < 0.0 || (high - low) > high * FLAT;
    let scale = Scale::over(low, high, 5, from_zero);
    let area = plot.area;
    let x_of = |value: f64| area.x + scale.share(value) * area.width;
    let ticks = scale.ticks();
    let labels: Vec<String> = ticks.iter().map(|tick| scale.write(*tick)).collect();
    let centres: Vec<f32> = ticks.iter().map(|tick| x_of(*tick)).collect();
    below(
        figure,
        &labels,
        &centres,
        area.bottom() + 6.0 + ROW / 2.0,
        ruler,
    );
    for (ix, series) in chart.series.iter().enumerate() {
        let ink = series_ink(chart, ix, Ink::Series(0));
        for (place, (x, y)) in series.at.iter().zip(&series.values).enumerate() {
            let Some(y) = y.filter(|y| y.is_finite() && x.is_finite()) else {
                continue;
            };
            let at = Point::new(x_of(*x), plot.y(y));
            figure.put(Part::Series(ix), spot(at, ink, ix));
            let value = |name: &str, fallback: &str, value: String| Reading {
                ink: None,
                name: if name.is_empty() { fallback } else { name }.to_owned(),
                value,
            };
            figure.stops.push(Stop {
                area: Area::around(at, TARGET, TARGET),
                at,
                line: None,
                dots: vec![(at, ink)],
                title: match chart.labels.get(place) {
                    Some(label) if chart.series.len() == 1 => label.clone(),
                    _ => series_name(chart, ix),
                },
                readings: vec![
                    value(&chart.x.name, "x", exact(*x, &chart.x.unit)),
                    value(&chart.y.name, "y", exact(y, &chart.y.unit)),
                ],
            });
        }
    }
}
