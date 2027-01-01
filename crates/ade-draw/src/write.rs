use std::fmt::Write as _;

use crate::figure::{Align, Face, Figure, Ink, Shape, Side};
use crate::model::{Kind, Picture};
use crate::shape::{Area, Point};

pub struct Palette<'a> {
    pub ink: &'a dyn Fn(Ink) -> String,
    pub sign: &'a dyn Fn(Kind) -> Option<String>,
    pub font: &'a str,
    pub mono: &'a str,
}

const BASELINE: f32 = 0.355;
const EDGE: f32 = 20.0;

pub(crate) fn safe(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn near(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}

pub fn head_points(tip: Point, towards: Point) -> [Point; 3] {
    let away = tip.from(towards).max(0.01);
    let (x, y) = ((towards.x - tip.x) / away, (towards.y - tip.y) / away);
    let back = tip.moved(x * 7.0, y * 7.0);
    [
        back.moved(-y * 3.5, x * 3.5),
        tip,
        back.moved(y * 3.5, -x * 3.5),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece {
    Move(Point),
    Line(Point),
    Bend(Point, Point),
}

pub fn pieces(points: &[Point], radius: f32) -> Vec<Piece> {
    let mut pieces = Vec::with_capacity(points.len() * 2);
    let Some(first) = points.first() else {
        return pieces;
    };
    pieces.push(Piece::Move(*first));
    for ix in 1..points.len() {
        let at = points[ix];
        let Some(next) = points.get(ix + 1).filter(|_| radius > 0.0) else {
            pieces.push(Piece::Line(at));
            continue;
        };
        let before = points[ix - 1];
        let (come, go) = (at.from(before), next.from(at));
        let bend = radius.min(come / 2.0).min(go / 2.0);
        if bend < 0.5 {
            pieces.push(Piece::Line(at));
            continue;
        }
        let towards = |other: Point, long: f32| {
            at.moved(
                (other.x - at.x) / long * bend,
                (other.y - at.y) / long * bend,
            )
        };
        pieces.push(Piece::Line(towards(before, come)));
        pieces.push(Piece::Bend(at, towards(*next, go)));
    }
    pieces
}

pub fn parted(points: &[Point], gap: Option<Area>) -> Vec<Vec<Point>> {
    let Some(gap) = gap else {
        return vec![points.to_vec()];
    };
    let mut parts = Vec::new();
    let mut part: Vec<Point> = points.first().into_iter().copied().collect();
    for pair in points.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let long = from.from(to);
        if !gap.is_cut_by(from, to) || long < 0.01 {
            part.push(to);
            continue;
        }
        let share = |value: f32, start: f32, end: f32| {
            if (end - start).abs() < 0.01 {
                None
            } else {
                Some((value - start) / (end - start))
            }
        };
        let is_level = (from.y - to.y).abs() < 0.25;
        let (one, other) = if is_level {
            (share(gap.x, from.x, to.x), share(gap.right(), from.x, to.x))
        } else {
            (
                share(gap.y, from.y, to.y),
                share(gap.bottom(), from.y, to.y),
            )
        };
        let (Some(one), Some(other)) = (one, other) else {
            part.push(to);
            continue;
        };
        let (enter, leave) = (one.min(other), one.max(other));
        let at = |share: f32| {
            Point::new(
                from.x + (to.x - from.x) * share,
                from.y + (to.y - from.y) * share,
            )
        };
        if enter > 0.0 {
            part.push(at(enter));
        }
        if part.len() > 1 {
            parts.push(std::mem::take(&mut part));
        }
        part.clear();
        if leave < 1.0 {
            part.push(at(leave));
            part.push(to);
        }
    }
    if part.len() > 1 {
        parts.push(part);
    }
    parts
}

fn path(points: &[Point], radius: f32) -> String {
    let mut text = String::new();
    for piece in pieces(points, radius) {
        let _ = match piece {
            Piece::Move(to) => write!(text, "M{} {}", near(to.x), near(to.y)),
            Piece::Line(to) => write!(text, "L{} {}", near(to.x), near(to.y)),
            Piece::Bend(by, to) => write!(
                text,
                "Q{} {} {} {}",
                near(by.x),
                near(by.y),
                near(to.x),
                near(to.y)
            ),
        };
    }
    text
}

pub fn svg(figure: &Figure, title: &str, palette: &Palette<'_>) -> String {
    let ink = palette.ink;
    let (width, height) = (figure.width + EDGE * 2.0, figure.height + EDGE * 2.0);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\" viewBox=\"{2} {2} \
         {0} {1}\" font-family=\"{3}\"><title>{4}</title><rect x=\"{2}\" y=\"{2}\" \
         width=\"{0}\" height=\"{1}\" fill=\"{5}\"/>",
        near(width),
        near(height),
        -EDGE,
        safe(palette.font),
        safe(title),
        ink(Ink::Ground),
    );
    for mark in &figure.marks {
        shape(&mut out, &mark.shape, palette);
    }
    out.push_str("</svg>\n");
    out
}

pub fn on_ground(picture: &Picture, ground: &str) -> String {
    let (width, height) = (picture.width + EDGE * 2.0, picture.height + EDGE * 2.0);
    let placed = format!("<svg x=\"{EDGE}\" y=\"{EDGE}\"");
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\" viewBox=\"0 0 {0} \
         {1}\"><rect width=\"{0}\" height=\"{1}\" fill=\"{ground}\"/>{2}</svg>\n",
        near(width),
        near(height),
        picture.svg.replacen("<svg", &placed, 1),
    )
}

fn shape(out: &mut String, shape: &Shape, palette: &Palette<'_>) {
    let ink = palette.ink;
    let _ = match shape {
        Shape::Box {
            area,
            radius,
            fill,
            edge,
            dashed,
        } => {
            let inset = if edge.is_some() { 0.5 } else { 0.0 };
            write!(
                out,
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\" \
                 stroke=\"{}\"{}/>",
                near(area.x + inset),
                near(area.y + inset),
                near(area.width - inset * 2.0),
                near(area.height - inset * 2.0),
                near(*radius),
                fill.map_or("none".to_owned(), ink),
                edge.map_or("none".to_owned(), ink),
                if *dashed {
                    " stroke-dasharray=\"4 3\""
                } else {
                    ""
                },
            )
        }
        Shape::Line {
            points,
            radius,
            ink: own,
            width,
            dashed,
            gap,
        } => parted(points, *gap).iter().try_for_each(|part| {
            write!(
                out,
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width}\" \
                 stroke-linejoin=\"round\"{}/>",
                path(part, *radius),
                ink(*own),
                if *dashed {
                    " stroke-dasharray=\"4 3\""
                } else {
                    ""
                },
            )
        }),
        Shape::Head {
            tip,
            towards,
            ink: own,
        } => {
            let [one, tip, other] = head_points(*tip, *towards);
            write!(
                out,
                "<path d=\"M{} {}L{} {}L{} {}Z\" fill=\"{}\"/>",
                near(one.x),
                near(one.y),
                near(tip.x),
                near(tip.y),
                near(other.x),
                near(other.y),
                ink(*own)
            )
        }
        Shape::Fill {
            points,
            ink: own,
            strength,
        } => write!(
            out,
            "<path d=\"{}Z\" fill=\"{}\" fill-opacity=\"{strength}\"/>",
            path(points, 0.0),
            ink(*own)
        ),
        Shape::Text {
            at,
            text,
            face,
            ink: own,
            align,
        } => text_mark(out, (*at, text, *face, *align), &ink(*own), palette),
        Shape::Sign {
            area,
            kind,
            ink: own,
        } => match (palette.sign)(*kind) {
            Some(sign) => write!(
                out,
                "<svg x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" viewBox=\"0 0 24 24\" \
                 fill=\"none\" stroke=\"{}\" stroke-width=\"2\" stroke-linecap=\"round\" \
                 stroke-linejoin=\"round\">{sign}</svg>",
                near(area.x),
                near(area.y),
                near(area.width),
                near(area.height),
                ink(*own)
            ),
            None => Ok(()),
        },
        Shape::Bar {
            area,
            end,
            ink: own,
        } => write!(
            out,
            "<path d=\"{}\" fill=\"{}\"/>",
            bar(*area, *end),
            ink(*own)
        ),
        Shape::Dot {
            at,
            radius,
            ink: own,
            ring,
        } => {
            let ring = ring.map_or(String::new(), |ring| {
                format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"{}\"/>",
                    near(at.x),
                    near(at.y),
                    near(radius + 2.5),
                    ink(ring)
                )
            });
            write!(
                out,
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>{ring}",
                near(at.x),
                near(at.y),
                near(*radius),
                ink(*own)
            )
        }
    };
}

fn text_mark(
    out: &mut String,
    (at, text, face, align): (Point, &str, Face, Align),
    ink: &str,
    palette: &Palette<'_>,
) -> std::fmt::Result {
    let anchor = match align {
        Align::Start => "",
        Align::Middle => " text-anchor=\"middle\"",
        Align::End => " text-anchor=\"end\"",
    };
    let family = if face == Face::Code {
        format!(" font-family=\"{}\"", safe(palette.mono))
    } else {
        String::new()
    };
    let weight = if face == Face::Name {
        " font-weight=\"500\""
    } else {
        ""
    };
    write!(
        out,
        "<text x=\"{}\" y=\"{}\" font-size=\"{}\" fill=\"{ink}\"{weight}{anchor}{family}>{}</text>",
        near(at.x),
        near(at.y + face.size() * BASELINE),
        face.size(),
        safe(text)
    )
}

pub const TIP: f32 = 3.0;

pub fn corners(area: Area, end: Side) -> [f32; 4] {
    let round = TIP.min(area.width / 2.0).min(area.height / 2.0);
    match end {
        Side::Top => [round, round, 0.0, 0.0],
        Side::Right => [0.0, round, round, 0.0],
        Side::Bottom => [0.0, 0.0, round, round],
        Side::Left => [round, 0.0, 0.0, round],
        Side::Every => [round.min(2.0); 4],
    }
}

fn bar(area: Area, end: Side) -> String {
    let [a, b, c, d] = corners(area, end);
    let (x, y, right, bottom) = (area.x, area.y, area.right(), area.bottom());
    let at = near;
    format!(
        "M{} {}H{}A{b} {b} 0 0 1 {} {}V{}A{c} {c} 0 0 1 {} {}H{}A{d} {d} 0 0 1 {} {}V{}A{a} {a} 0 \
         0 1 {} {}Z",
        at(x + a),
        at(y),
        at(right - b),
        at(right),
        at(y + b),
        at(bottom - c),
        at(right - c),
        at(bottom),
        at(x + d),
        at(x),
        at(bottom - d),
        at(y + a),
        at(x + a),
        at(y)
    )
}
