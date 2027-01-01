pub mod ask;
pub mod card;
pub mod chart;
pub mod diagram;
pub mod figure;
pub mod graph;
pub mod mermaid;
pub mod model;
pub mod picture;
pub mod ruler;
pub mod sequence;
pub mod shape;
pub mod table;
pub mod timeline;
mod tint;
pub mod words;
pub mod write;

pub use figure::{Align, Face, Figure, Ink, Mark, Part, Reading, Shape, Side, Stop};
pub use model::{
    Actor, Axis, Body, Chart, Diagram, Direction, Drawing, Edge, Form, Frame, Heads, Kind, Limit,
    Look, Moment, Node, Picture, Sequence, Series, Step, Style, Timeline,
};
pub use ruler::{Guess, Ruler};
pub use shape::{Area, Point};
pub use tint::Shade;

impl Drawing {
    pub fn figure(&self, room: f32, ruler: &dyn Ruler) -> Figure {
        match &self.body {
            Body::Diagram(diagram) => diagram::figure(diagram, room, ruler),
            Body::Sequence(sequence) => sequence::figure(sequence, room, ruler),
            Body::Timeline(timeline) => timeline::figure(timeline, room, ruler),
            Body::Chart(chart) => {
                let tongue = chart::Tongue::of(&[&self.title, &self.says]);
                chart::figure(chart, tongue, room, ruler)
            }
            Body::Picture(picture) => Figure {
                width: picture.width,
                height: picture.height,
                ..Figure::default()
            },
        }
    }

    pub fn spoken(&self) -> String {
        words::spoken(self)
    }
}
