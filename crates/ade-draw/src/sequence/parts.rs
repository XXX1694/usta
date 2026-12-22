use super::columns::Columns;
use super::{DROP, LINE, PAD, SIGN, TURN};
use crate::diagram::head;
use crate::figure::{Align, Face, Figure, Ink, Part, Shape};
use crate::model::Actor;
use crate::ruler::{Ruler, fitted};
use crate::shape::{Area, Point};

const INDENT: f32 = 10.0;

pub(super) struct Block {
    pub top: f32,
    pub word: String,
    pub label: Vec<String>,
    pub turns: Vec<(f32, Vec<String>)>,
    pub low: f32,
    pub high: f32,
    pub inner: usize,
}

pub(super) struct Pen<'a> {
    pub figure: Figure,
    pub columns: &'a Columns,
    pub ruler: &'a dyn Ruler,
    pub breaks: Vec<(f32, f32, f32, f32)>,
}

impl Pen<'_> {
    pub(super) fn write(&mut self, part: Part, lines: &[String], centre: Point, ink: Ink) {
        let top = centre.y - LINE * (lines.len() as f32 - 1.0) / 2.0;
        let mut half = 0.0f32;
        for (row, line) in lines.iter().enumerate() {
            let at = Point::new(centre.x, top + LINE * row as f32);
            self.figure
                .write(part, at, line, Face::Label, ink, Align::Middle);
            half = half.max(self.ruler.width(line, Face::Label) / 2.0);
        }
        let tall = LINE * lines.len() as f32 / 2.0;
        self.keep_free(
            centre.x - half - 4.0,
            centre.x + half + 4.0,
            centre.y - tall,
            centre.y + tall,
        );
    }

    pub(super) fn keep_free(&mut self, left: f32, right: f32, top: f32, bottom: f32) {
        self.breaks.push((left, right, top, bottom));
    }
}

pub(super) fn rule(from: Point, to: Point, ink: Ink, dashed: bool) -> Shape {
    Shape::Line {
        points: vec![from, to],
        radius: 0.0,
        ink,
        width: 1.0,
        dashed,
        gap: None,
    }
}

pub(super) fn arrow(
    figure: &mut Figure,
    part: Part,
    (from, to, y): (f32, f32, f32),
    ink: Ink,
    reply: bool,
) {
    let (from, to) = (Point::new(from, y), Point::new(to, y));
    figure.put(part, rule(from, to, ink, reply));
    head(figure, part, from, to, ink);
}

pub(super) fn turned(
    pen: &mut Pen<'_>,
    part: Part,
    (x, y): (f32, f32),
    lines: &[String],
    ink: Ink,
) -> f32 {
    let tall = (LINE * lines.len() as f32).max(16.0);
    let top = y + DROP;
    let bottom = top + tall;
    let points = vec![
        Point::new(x, top),
        Point::new(x + TURN - 6.0, top),
        Point::new(x + TURN - 6.0, bottom),
        Point::new(x, bottom),
    ];
    head(&mut pen.figure, part, points[2], points[3], ink);
    pen.figure.put(
        part,
        Shape::Line {
            points,
            radius: 6.0,
            ink,
            width: 1.0,
            dashed: false,
            gap: None,
        },
    );
    for (row, line) in lines.iter().enumerate() {
        let at = Point::new(x + TURN + 4.0, top + LINE * (row as f32 + 0.5));
        pen.figure
            .write(part, at, line, Face::Label, Ink::Quiet, Align::Start);
    }
    bottom + 4.0
}

pub(super) fn note(
    pen: &mut Pen<'_>,
    part: Part,
    (from, to): (usize, usize),
    lines: &[String],
    y: f32,
) -> f32 {
    let (one, other) = (pen.columns.x[from.min(to)], pen.columns.x[from.max(to)]);
    let ruler = pen.ruler;
    let wide = lines
        .iter()
        .map(|line| ruler.width(line, Face::Label))
        .fold(0.0, f32::max);
    let half = (wide / 2.0 + PAD).max((other - one) / 2.0 + 20.0);
    let centre = (one + other) / 2.0;
    let tall = LINE * lines.len().max(1) as f32 + 10.0;
    let area = Area::new((centre - half).max(0.0), y + DROP, half * 2.0, tall);
    pen.figure.put(
        part,
        Shape::Box {
            area,
            radius: 5.0,
            fill: Some(Ink::Inset),
            edge: None,
            dashed: false,
        },
    );
    pen.write(part, lines, Point::new(centre, area.centre().y), Ink::Quiet);
    pen.keep_free(area.x, area.right(), area.y, area.bottom());
    area.bottom() + 2.0
}

pub(super) fn frame(pen: &mut Pen<'_>, block: &Block, bottom: f32) -> (Area, Vec<f32>) {
    let columns = pen.columns;
    let (first, last) = (columns.x[0], columns.x[columns.x.len() - 1]);
    let (low, high) = if block.low > block.high {
        (first, last)
    } else {
        (block.low, block.high)
    };
    let grow = 14.0 + INDENT * block.inner.min(3) as f32;
    let left = (low - grow).max(0.0);
    let title = [&block.word, &block.label.join(" ")].map(|text| text.trim().to_owned());
    let wide = title
        .iter()
        .map(|text| pen.ruler.width(text, Face::Label))
        .sum::<f32>()
        + 34.0;
    let right = (high + grow)
        .max(left + wide)
        .min(pen.figure.width.max(left + wide));
    let middle = block.top + LINE / 2.0 + 5.0;
    let [word, label] = title;
    let mut x = left + 10.0;
    for (text, ink) in [(word, Ink::Text), (label, Ink::Quiet)] {
        if text.is_empty() {
            continue;
        }
        let text = fitted(&text, Face::Label, right - x - 6.0, pen.ruler);
        let own = pen.ruler.width(&text, Face::Label);
        pen.figure.write(
            Part::Plain,
            Point::new(x, middle),
            &text,
            Face::Label,
            ink,
            Align::Start,
        );
        pen.keep_free(
            x - 3.0,
            x + own + 3.0,
            middle - LINE / 2.0,
            middle + LINE / 2.0,
        );
        x += own + 8.0;
    }
    for (y, label) in &block.turns {
        let text = if label.is_empty() {
            "else".to_owned()
        } else {
            label.join(" ")
        };
        let text = fitted(&text, Face::Label, right - left - 20.0, pen.ruler);
        let own = pen.ruler.width(&text, Face::Label);
        let at = Point::new(left + 10.0, y + LINE / 2.0 + 4.0);
        pen.figure.write(
            Part::Plain,
            at,
            &text,
            Face::Label,
            Ink::Quiet,
            Align::Start,
        );
        pen.keep_free(
            at.x - 3.0,
            at.x + own + 3.0,
            at.y - LINE / 2.0,
            at.y + LINE / 2.0,
        );
    }
    let area = Area::new(left, block.top, right - left, bottom - block.top);
    (area, block.turns.iter().map(|(y, _)| *y).collect())
}

pub(super) fn free(
    breaks: &[(f32, f32, f32, f32)],
    x: f32,
    top: f32,
    bottom: f32,
) -> Vec<(f32, f32)> {
    let mut taken: Vec<(f32, f32)> = breaks
        .iter()
        .filter(|(left, right, _, _)| *left < x && x < *right)
        .map(|(_, _, from, to)| (*from, *to))
        .collect();
    taken.sort_by(|one, other| one.0.total_cmp(&other.0));
    let mut parts = Vec::new();
    let mut from = top;
    for (start, end) in taken {
        if start > from + 1.0 {
            parts.push((from, start));
        }
        from = from.max(end);
    }
    if bottom > from + 1.0 {
        parts.push((from, bottom));
    }
    parts
}

pub(super) fn name(figure: &mut Figure, columns: &Columns, ix: usize, actor: &Actor) {
    let part = Part::Node(ix);
    let half = columns.half[ix];
    let area = Area::new(columns.x[ix] - half, 0.0, half * 2.0, super::BOX);
    figure.put(
        part,
        Shape::Box {
            area,
            radius: 6.0,
            fill: Some(Ink::Ground),
            edge: Some(Ink::Edge),
            dashed: false,
        },
    );
    let middle = area.centre();
    match actor.kind {
        Some(kind) => {
            let sign = Area::new(area.x + PAD, middle.y - SIGN / 2.0, SIGN, SIGN);
            figure.put(
                part,
                Shape::Sign {
                    area: sign,
                    kind,
                    ink: Ink::Quiet,
                },
            );
            let at = Point::new(sign.right() + 8.0, middle.y);
            figure.write(
                part,
                at,
                &columns.names[ix],
                Face::Name,
                Ink::Text,
                Align::Start,
            );
        }
        None => figure.write(
            part,
            middle,
            &columns.names[ix],
            Face::Name,
            Ink::Text,
            Align::Middle,
        ),
    }
    figure.spots.push((part, area));
}
