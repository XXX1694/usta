use crate::model::Kind;
use crate::shape::{Area, Point};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Name,
    Note,
    Label,
    Group,
    Code,
    Figure,
}

impl Face {
    pub fn size(self) -> f32 {
        match self {
            Face::Name => 14.0,
            Face::Note | Face::Label | Face::Group | Face::Code => 12.0,
            Face::Figure => 12.0,
        }
    }

    pub fn line(self) -> f32 {
        match self {
            Face::Name => 18.0,
            Face::Note | Face::Label | Face::Group | Face::Figure => 16.0,
            Face::Code => 18.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ink {
    Ground,
    Inset,
    Hairline,
    Edge,
    Line,
    Text,
    Quiet,
    Idle,
    Accent,
    Series(u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    Middle,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Plain,
    Node(usize),
    Edge(usize),
    Group(usize),
    Series(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Box {
        area: Area,
        radius: f32,
        fill: Option<Ink>,
        edge: Option<Ink>,
        dashed: bool,
    },
    Line {
        points: Vec<Point>,
        radius: f32,
        ink: Ink,
        width: f32,
        dashed: bool,
        gap: Option<Area>,
    },
    Head {
        tip: Point,
        towards: Point,
        ink: Ink,
    },
    Fill {
        points: Vec<Point>,
        ink: Ink,
        strength: f32,
    },
    Text {
        at: Point,
        text: String,
        face: Face,
        ink: Ink,
        align: Align,
    },
    Sign {
        area: Area,
        kind: Kind,
        ink: Ink,
    },
    Dot {
        at: Point,
        radius: f32,
        ink: Ink,
        ring: Option<Ink>,
    },
    Bar {
        area: Area,
        end: Side,
        ink: Ink,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
    Every,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub ink: Option<Ink>,
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub area: Area,
    pub at: Point,
    pub line: Option<(Point, Point)>,
    pub dots: Vec<(Point, Ink)>,
    pub title: String,
    pub readings: Vec<Reading>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub part: Part,
    pub shape: Shape,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figure {
    pub width: f32,
    pub height: f32,
    pub marks: Vec<Mark>,
    pub spots: Vec<(Part, Area)>,
    pub ties: Vec<(usize, usize)>,
    pub stops: Vec<Stop>,
}

impl Figure {
    pub fn put(&mut self, part: Part, shape: Shape) {
        self.marks.push(Mark { part, shape });
    }

    pub fn write(&mut self, part: Part, at: Point, text: &str, face: Face, ink: Ink, align: Align) {
        self.put(
            part,
            Shape::Text {
                at,
                text: text.to_owned(),
                face,
                ink,
                align,
            },
        );
    }
}
