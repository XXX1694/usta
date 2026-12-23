use crate::figure::{Align, Face, Figure, Ink, Part, Shape};
use crate::model::Timeline;
use crate::ruler::{Ruler, fitted, wrap};
use crate::shape::{Area, Point};

const DOT: f32 = 4.0;
const GAP: f32 = 16.0;
const NAME: f32 = 20.0;
const NOTE: f32 = 17.0;
const APART: f32 = 18.0;
const WHEN: f32 = 0.28;

pub fn figure(timeline: &Timeline, room: f32, ruler: &dyn Ruler) -> Figure {
    let whens: Vec<String> = timeline
        .moments
        .iter()
        .map(|moment| fitted(&moment.when, Face::Figure, room * WHEN, ruler))
        .collect();
    let widest = whens
        .iter()
        .map(|when| ruler.width(when, Face::Figure))
        .fold(0.0, f32::max)
        .ceil();
    let rail = if widest > 0.0 {
        widest + GAP
    } else {
        DOT + 2.0
    };
    let left = rail + GAP + 2.0;
    let mut figure = Figure {
        width: room,
        ..Figure::default()
    };
    let mut y = 0.0;
    let mut dots: Vec<f32> = Vec::new();
    let mut section = "";
    for (ix, moment) in timeline.moments.iter().enumerate() {
        let part = Part::Node(ix);
        if moment.section != section {
            section = &moment.section;
            y += if ix > 0 { 6.0 } else { 0.0 };
            let at = Point::new(left, y + NOTE / 2.0);
            let text = fitted(section, Face::Group, room - left, ruler);
            figure.write(
                Part::Plain,
                at,
                &text,
                Face::Group,
                Ink::Quiet,
                Align::Start,
            );
            y += NOTE + 8.0;
        }
        let top = y;
        let middle = y + NAME / 2.0;
        figure.write(
            part,
            Point::new(widest, middle),
            &whens[ix],
            Face::Figure,
            if moment.matters {
                Ink::Text
            } else {
                Ink::Quiet
            },
            Align::End,
        );
        dots.push(middle);
        for line in wrap(&moment.name, Face::Name, room - left, 2, ruler) {
            let at = Point::new(left, y + NAME / 2.0);
            figure.write(part, at, &line, Face::Name, Ink::Text, Align::Start);
            y += NAME;
        }
        for line in wrap(&moment.note, Face::Note, room - left, 4, ruler) {
            let at = Point::new(left, y + NOTE / 2.0);
            figure.write(part, at, &line, Face::Note, Ink::Quiet, Align::Start);
            y += NOTE;
        }
        let ink = if moment.matters {
            Ink::Accent
        } else {
            Ink::Quiet
        };
        figure.put(
            part,
            Shape::Dot {
                at: Point::new(rail, middle),
                radius: DOT,
                ink,
                ring: None,
            },
        );
        figure
            .spots
            .push((part, Area::new(0.0, top, room, y - top)));
        y += APART;
    }
    for pair in dots.windows(2) {
        figure.put(
            Part::Plain,
            Shape::Line {
                points: vec![
                    Point::new(rail, pair[0] + DOT + 5.0),
                    Point::new(rail, pair[1] - DOT - 5.0),
                ],
                radius: 0.0,
                ink: Ink::Edge,
                width: 1.0,
                dashed: false,
                gap: None,
            },
        );
    }
    figure.height = (y - APART).max(0.0);
    figure
}
