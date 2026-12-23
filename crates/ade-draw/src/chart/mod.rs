mod bars;
mod dates;
mod lines;
mod lying;
pub mod scale;
mod share;
mod tongue;

use crate::figure::{Align, Face, Figure, Ink, Part, Reading, Shape};
use crate::model::{Chart, Form};
use crate::ruler::{Ruler, fitted};
use crate::shape::{Area, Point};
use scale::{Scale, exact, with_unit};
pub use tongue::Tongue;

const PLOT: f32 = 208.0;
const ROW: f32 = 16.0;
const AIR: f32 = 8.0;
const CONTEXT: u8 = 4;
const PARTS: usize = 5;

pub fn figure(chart: &Chart, tongue: Tongue, room: f32, ruler: &dyn Ruler) -> Figure {
    match chart.form {
        Form::Share if (2..=PARTS).contains(&chart.count()) && share::adds_up(chart) => {
            share::figure(chart, room, ruler)
        }
        Form::Share => lying::figure(&share::ranked(chart), room, ruler),
        Form::Bar | Form::Stacked => {
            let lies = chart
                .lying
                .unwrap_or_else(|| bars::is_cramped(chart, room, ruler));
            if lies {
                lying::figure(chart, room, ruler)
            } else {
                bars::figure(chart, tongue, room, ruler)
            }
        }
        Form::Line | Form::Area | Form::Scatter => lines::figure(chart, tongue, room, ruler),
    }
}

fn is_told(name: &str, matters: Option<&str>) -> bool {
    matters.is_some_and(|matters| matters.trim().eq_ignore_ascii_case(name.trim()))
}

fn names_a_series(chart: &Chart) -> bool {
    let matters = chart.matters.as_deref();
    let named = |name: &str| is_told(name, matters);
    chart.series.iter().any(|series| named(&series.name))
}

fn series_ink(chart: &Chart, ix: usize, alone: Ink) -> Ink {
    if names_a_series(chart) {
        return if is_told(&chart.series[ix].name, chart.matters.as_deref()) {
            Ink::Accent
        } else {
            Ink::Series(CONTEXT)
        };
    }
    if chart.series.len() == 1 {
        return alone;
    }
    Ink::Series(u8::try_from(ix).unwrap_or(CONTEXT).min(CONTEXT))
}

fn bar_ink(chart: &Chart, series: usize, place: usize) -> Ink {
    let matters = chart.matters.as_deref();
    let one_matters = (0..chart.count()).any(|ix| is_told(&chart.label(ix), matters));
    if chart.series.len() == 1 && one_matters {
        return if is_told(&chart.label(place), matters) {
            Ink::Accent
        } else {
            Ink::Series(CONTEXT)
        };
    }
    series_ink(chart, series, Ink::Series(0))
}

fn caption(chart: &Chart) -> String {
    let axis = &chart.y;
    match (axis.name.is_empty(), short(&axis.unit) == axis.unit) {
        (true, _) => String::new(),
        (false, true) => axis.name.clone(),
        (false, false) => format!("{}, {}", axis.name, axis.unit),
    }
}

fn series_name(chart: &Chart, ix: usize) -> String {
    let name = &chart.series[ix].name;
    if !name.is_empty() {
        return name.clone();
    }
    if chart.series.len() == 1 {
        return chart.y.name.clone();
    }
    (ix + 1).to_string()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Keys {
    Hidden,
    Lines,
    Blocks,
    Dots,
}

fn head(figure: &mut Figure, chart: &Chart, ruler: &dyn Ruler, keys: Keys) -> f32 {
    let mut y = 0.0;
    let caption = caption(chart);
    if !caption.is_empty() {
        let text = fitted(&caption, Face::Note, figure.width, ruler);
        figure.write(
            Part::Plain,
            Point::new(0.0, y + ROW / 2.0),
            &text,
            Face::Note,
            Ink::Quiet,
            Align::Start,
        );
        y += ROW + AIR;
    }
    if keys != Keys::Hidden && chart.series.len() > 1 {
        y = legend(figure, chart, ruler, y, keys) + AIR;
    }
    if y > 0.0 { y + 4.0 } else { AIR }
}

fn legend(figure: &mut Figure, chart: &Chart, ruler: &dyn Ruler, mut y: f32, keys: Keys) -> f32 {
    let key = if keys == Keys::Lines { 14.0 } else { 9.0 };
    let mut x = 0.0;
    for ix in 0..chart.series.len() {
        let name = fitted(
            &series_name(chart, ix),
            Face::Note,
            figure.width / 2.0,
            ruler,
        );
        let wide = key + 6.0 + ruler.width(&name, Face::Note);
        if x > 0.0 && x + wide > figure.width {
            x = 0.0;
            y += ROW + 4.0;
        }
        let ink = series_ink(chart, ix, Ink::Series(0));
        let middle = y + ROW / 2.0;
        let part = Part::Series(ix);
        let area = Area::new(x, middle - key / 2.0, key, key);
        figure.put(
            part,
            match keys {
                Keys::Lines => stroke(
                    vec![Point::new(x, middle), Point::new(x + key, middle)],
                    ink,
                ),
                Keys::Dots => spot(area.centre(), ink, ix),
                Keys::Blocks | Keys::Hidden => block(area, ink),
            },
        );
        let at = Point::new(x + key + 6.0, middle);
        figure.write(part, at, &name, Face::Note, Ink::Quiet, Align::Start);
        x += wide + 18.0;
    }
    y + ROW
}

fn block(area: Area, ink: Ink) -> Shape {
    Shape::Box {
        area,
        radius: 2.0,
        fill: Some(ink),
        edge: None,
        dashed: false,
    }
}

const SPOT: f32 = 4.0;

fn spot(at: Point, ink: Ink, series: usize) -> Shape {
    let is_hollow = series == 1;
    Shape::Dot {
        at,
        radius: if is_hollow { SPOT - 1.5 } else { SPOT },
        ink: if is_hollow { Ink::Ground } else { ink },
        ring: is_hollow.then_some(ink),
    }
}

fn stroke(points: Vec<Point>, ink: Ink) -> Shape {
    Shape::Line {
        points,
        radius: 0.0,
        ink,
        width: 2.0,
        dashed: false,
        gap: None,
    }
}

fn hairline(from: Point, to: Point, ink: Ink) -> Shape {
    Shape::Line {
        points: vec![from, to],
        radius: 0.0,
        ink,
        width: 1.0,
        dashed: false,
        gap: None,
    }
}

fn numbers(chart: &Chart) -> impl Iterator<Item = f64> + '_ {
    let values = chart.series.iter().flat_map(|series| &series.values);
    values
        .filter_map(|value| *value)
        .filter(|value| value.is_finite())
}

fn reach(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
        (low.min(value), high.max(value))
    })
}

struct Plot {
    area: Area,
    scale: Scale,
}

impl Plot {
    fn y(&self, value: f64) -> f32 {
        self.area.bottom() - self.scale.share(value).clamp(0.0, 1.0) * self.area.height
    }

    fn grid(&self, figure: &mut Figure, unit: &str) {
        for tick in self.scale.ticks() {
            let y = self.y(tick).round();
            let is_base = tick == 0.0;
            let ink = if is_base { Ink::Edge } else { Ink::Hairline };
            let (from, to) = (Point::new(self.area.x, y), Point::new(self.area.right(), y));
            figure.put(Part::Plain, hairline(from, to, ink));
            let text = with_unit(&self.scale.write(tick), short(unit));
            let at = Point::new(self.area.x - AIR, y);
            figure.write(Part::Plain, at, &text, Face::Figure, Ink::Idle, Align::End);
        }
    }

    fn limits(&self, figure: &mut Figure, chart: &Chart, ruler: &dyn Ruler) {
        for limit in &chart.limits {
            let y = self.y(limit.value).round();
            figure.put(
                Part::Plain,
                Shape::Line {
                    points: vec![Point::new(self.area.x, y), Point::new(self.area.right(), y)],
                    radius: 0.0,
                    ink: Ink::Quiet,
                    width: 1.5,
                    dashed: true,
                    gap: None,
                },
            );
            let value = exact(limit.value, &chart.y.unit);
            let text = format!("{} {value}", limit.name);
            let text = fitted(text.trim(), Face::Note, self.area.width, ruler);
            let over = y - ROW / 2.0 - 2.0;
            let at = Point::new(
                self.area.x + 4.0,
                if over < self.area.y {
                    y + ROW / 2.0 + 2.0
                } else {
                    over
                },
            );
            figure.write(Part::Plain, at, &text, Face::Note, Ink::Quiet, Align::Start);
        }
    }
}

const CLOSE: [&str; 7] = ["%", "$", "€", "£", "₸", "₽", "°"];

fn short(unit: &str) -> &str {
    if CLOSE.contains(&unit) { unit } else { "" }
}

fn tick_room(scale: &Scale, unit: &str, ruler: &dyn Ruler) -> f32 {
    scale
        .ticks()
        .iter()
        .map(|tick| ruler.width(&with_unit(&scale.write(*tick), short(unit)), Face::Figure))
        .fold(0.0, f32::max)
        .ceil()
        + AIR
}

fn below(figure: &mut Figure, labels: &[String], centres: &[f32], y: f32, ruler: &dyn Ruler) {
    let wide: Vec<f32> = labels
        .iter()
        .map(|label| ruler.width(label, Face::Figure))
        .collect();
    let edge = figure.width;
    let placed = |ix: usize| {
        let half = wide[ix] / 2.0;
        let left = (centres[ix] - half).min(edge - wide[ix]).max(0.0);
        (left, left + wide[ix])
    };
    let count = labels.len();
    let shown = |step: usize| (0..count).rev().step_by(step).collect::<Vec<usize>>();
    let step = (1..=count.max(1)).find(|step| {
        shown(*step).windows(2).all(|pair| {
            let (later, earlier) = (placed(pair[0]), placed(pair[1]));
            earlier.1 + 12.0 <= later.0
        })
    });
    for ix in shown(step.unwrap_or(1)) {
        let at = Point::new(placed(ix).0, y);
        figure.write(
            Part::Plain,
            at,
            &labels[ix],
            Face::Figure,
            Ink::Idle,
            Align::Start,
        );
    }
}

fn reading(chart: &Chart, series: usize, place: usize, ink: Ink) -> Option<Reading> {
    let value = chart.series[series].values.get(place).copied().flatten()?;
    Some(Reading {
        ink: Some(ink),
        name: series_name(chart, series),
        value: exact(value, &chart.y.unit),
    })
}

fn foot(figure: &mut Figure, chart: &Chart, y: f32, right: f32) -> f32 {
    if chart.x.name.is_empty() {
        return y;
    }
    let text = if chart.x.unit.is_empty() {
        chart.x.name.clone()
    } else {
        format!("{}, {}", chart.x.name, chart.x.unit)
    };
    let at = Point::new(right, y + ROW / 2.0 + 2.0);
    figure.write(Part::Plain, at, &text, Face::Note, Ink::Quiet, Align::End);
    y + ROW + 4.0
}
