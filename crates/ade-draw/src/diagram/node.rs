use super::Measure;
use crate::figure::{Align, Face, Figure, Ink, Part, Shape};
use crate::graph::Extent;
use crate::model::{Look, Node};
use crate::ruler::{Ruler, fitted, wrap};
use crate::shape::{Area, Point};

const PAD: f32 = 12.0;
const SIGN: f32 = 16.0;
const SIGN_GAP: f32 = 8.0;
const LEAST: f32 = 56.0;
const RADIUS: f32 = 6.0;
const DOT: f32 = 6.0;
const REACH: f32 = 6.0;

pub(super) struct Written {
    names: Vec<String>,
    notes: Vec<String>,
    lines: Vec<String>,
    pub area: Extent,
}

pub(super) fn written(node: &Node, measure: Measure, ruler: &dyn Ruler) -> Written {
    if matches!(node.look, Look::Start | Look::End) {
        return Written {
            names: Vec::new(),
            notes: Vec::new(),
            lines: Vec::new(),
            area: Extent {
                across: DOT * 2.0,
                along: DOT * 2.0,
            },
        };
    }
    let names = wrap(&node.name, Face::Name, measure.name, measure.lines, ruler);
    let notes = wrap(&node.note, Face::Note, measure.name + 8.0, 2, ruler);
    let lines: Vec<String> = node
        .lines
        .iter()
        .map(|line| fitted(line, Face::Code, measure.name + 60.0, ruler))
        .collect();
    let widest = |lines: &[String], face: Face| {
        lines
            .iter()
            .map(|line| ruler.width(line, face))
            .fold(0.0, f32::max)
    };
    let text = widest(&names, Face::Name).max(widest(&notes, Face::Note));
    let sign = if has_sign(node) { SIGN + SIGN_GAP } else { 0.0 };
    let round = if node.look == Look::Round || node.look == Look::Choice {
        4.0
    } else {
        0.0
    };
    let across = (text + sign)
        .max(widest(&lines, Face::Code))
        .max(LEAST - PAD * 2.0)
        + (PAD + round) * 2.0;
    let along = 18.0
        + names.len() as f32 * Face::Name.line()
        + notes.len() as f32 * Face::Note.line()
        + if lines.is_empty() {
            0.0
        } else {
            lines.len() as f32 * Face::Code.line() + 8.0
        };
    Written {
        names,
        notes,
        lines,
        area: Extent {
            across: (across / 2.0).ceil() * 2.0,
            along,
        },
    }
}

fn has_sign(node: &Node) -> bool {
    node.kind.is_some() || node.look == Look::Choice
}

pub(super) fn draw(figure: &mut Figure, ix: usize, node: &Node, written: &Written, area: Area) {
    let part = Part::Node(ix);
    let ink = if node.matters { Ink::Accent } else { Ink::Edge };
    match node.look {
        Look::Start => {
            figure.put(
                part,
                Shape::Dot {
                    at: area.centre(),
                    radius: DOT,
                    ink: Ink::Text,
                    ring: None,
                },
            );
            return;
        }
        Look::End => {
            figure.put(
                part,
                Shape::Dot {
                    at: area.centre(),
                    radius: DOT - 2.5,
                    ink: Ink::Text,
                    ring: Some(Ink::Text),
                },
            );
            return;
        }
        _ => {}
    }
    let radius = match node.look {
        Look::Round | Look::Choice => (area.height / 2.0).min(20.0),
        _ => RADIUS,
    };
    figure.put(
        part,
        Shape::Box {
            area,
            radius,
            fill: Some(Ink::Ground),
            edge: Some(ink),
            dashed: false,
        },
    );
    let round = if radius > RADIUS { 4.0 } else { 0.0 };
    let head = written.names.len() as f32 * Face::Name.line()
        + written.notes.len() as f32 * Face::Note.line();
    let body = if written.lines.is_empty() {
        0.0
    } else {
        written.lines.len() as f32 * Face::Code.line() + 8.0
    };
    let mut y = area.y + (area.height - head - body) / 2.0;
    let mut x = area.x + PAD + round;
    if has_sign(node) {
        let sign = Area::new(x, y + (Face::Name.line() - SIGN) / 2.0, SIGN, SIGN);
        let ink = if node.matters {
            Ink::Accent
        } else {
            Ink::Quiet
        };
        match node.kind {
            Some(kind) => figure.put(
                part,
                Shape::Sign {
                    area: sign,
                    kind,
                    ink,
                },
            ),
            None => figure.put(part, diamond(sign.centre(), ink)),
        }
        x += SIGN + SIGN_GAP;
    }
    let is_bare = !has_sign(node) && written.lines.is_empty();
    let (x, align) = if is_bare {
        (area.centre().x, Align::Middle)
    } else {
        (x, Align::Start)
    };
    for name in &written.names {
        let line = Face::Name.line();
        figure.write(
            part,
            Point::new(x, y + line / 2.0),
            name,
            Face::Name,
            Ink::Text,
            align,
        );
        y += line;
    }
    for note in &written.notes {
        let line = Face::Note.line();
        figure.write(
            part,
            Point::new(x, y + line / 2.0),
            note,
            Face::Note,
            Ink::Quiet,
            align,
        );
        y += line;
    }
    if written.lines.is_empty() {
        return;
    }
    y += 4.0;
    figure.put(
        part,
        Shape::Line {
            points: vec![Point::new(area.x, y), Point::new(area.right(), y)],
            radius: 0.0,
            ink: Ink::Edge,
            width: 1.0,
            dashed: false,
            gap: None,
        },
    );
    y += 4.0;
    for text in &written.lines {
        let line = Face::Code.line();
        let at = Point::new(area.x + PAD, y + line / 2.0);
        figure.write(part, at, text, Face::Code, Ink::Quiet, Align::Start);
        y += line;
    }
}

fn diamond(at: Point, ink: Ink) -> Shape {
    Shape::Line {
        points: vec![
            at.moved(0.0, -REACH),
            at.moved(REACH, 0.0),
            at.moved(0.0, REACH),
            at.moved(-REACH, 0.0),
            at.moved(0.0, -REACH),
        ],
        radius: 0.0,
        ink,
        width: 1.25,
        dashed: false,
        gap: None,
    }
}
