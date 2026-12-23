mod columns;
mod parts;

use crate::figure::{Figure, Ink, Part, Shape};
use crate::model::{Sequence, Step};
use crate::ruler::Ruler;
use crate::shape::Point;
use columns::{Columns, columns};
use parts::{Block, Pen, arrow, frame, free, name, note, rule, turned};

const PAD: f32 = 12.0;
const SIGN: f32 = 16.0;
const BOX: f32 = 36.0;
const LINE: f32 = 16.0;
const TURN: f32 = 26.0;
const DROP: f32 = 16.0;
const ACROSS: [f32; 4] = [168.0, 128.0, 100.0, 76.0];

pub fn figure(sequence: &Sequence, room: f32, ruler: &dyn Ruler) -> Figure {
    if sequence.actors.is_empty() {
        return Figure::default();
    }
    let mut found = columns(sequence, ACROSS[0], room, ruler);
    for across in &ACROSS[1..] {
        if found.width <= room {
            break;
        }
        found = columns(sequence, *across, room, ruler);
    }
    paint(sequence, &found, ruler)
}

fn paint(sequence: &Sequence, columns: &Columns, ruler: &dyn Ruler) -> Figure {
    let mut pen = Pen {
        figure: Figure {
            width: columns.width,
            ..Figure::default()
        },
        columns,
        ruler,
        breaks: Vec::new(),
    };
    let mut y = columns.head + 10.0;
    let mut open: Vec<Block> = Vec::new();
    let mut closed: Vec<(Block, f32)> = Vec::new();
    for (ix, step) in sequence.steps.iter().enumerate() {
        let lines = &columns.texts[ix];
        let part = Part::Edge(ix);
        match step {
            Step::Message {
                from,
                to,
                reply,
                matters,
                ..
            } => {
                let (one, other) = (columns.x[*from], columns.x[*to]);
                let ink = if *matters { Ink::Accent } else { Ink::Line };
                let reach = if from == to {
                    y = turned(&mut pen, part, (one, y), lines, ink);
                    pen.figure.ties.push((*from, *to));
                    one + TURN
                } else {
                    let tall = LINE * lines.len() as f32;
                    y += DROP - 6.0;
                    if !lines.is_empty() {
                        let centre = Point::new((one + other) / 2.0, y + tall / 2.0);
                        pen.write(part, lines, centre, Ink::Quiet);
                        y += tall;
                    }
                    y += 7.0;
                    arrow(&mut pen.figure, part, (one, other, y), ink, *reply);
                    pen.figure.ties.push((*from, *to));
                    y += 3.0;
                    other
                };
                for block in &mut open {
                    block.low = block.low.min(one.min(reach));
                    block.high = block.high.max(one.max(reach));
                }
            }
            Step::Note { from, to, .. } => {
                y = note(&mut pen, part, (*from, *to), lines, y);
                for block in &mut open {
                    block.low = block.low.min(columns.x[*from.min(to)]);
                    block.high = block.high.max(columns.x[*from.max(to)]);
                }
                pen.figure.ties.push((*from, *to));
            }
            Step::Open { word, .. } => {
                y += DROP;
                for block in &mut open {
                    block.inner += 1;
                }
                open.push(Block {
                    top: y,
                    word: word.clone(),
                    label: lines.clone(),
                    turns: Vec::new(),
                    low: f32::MAX,
                    high: f32::MIN,
                    inner: 0,
                });
                y += LINE + 10.0;
                pen.figure.ties.push((usize::MAX, usize::MAX));
            }
            Step::Else { .. } => {
                y += DROP;
                if let Some(block) = open.last_mut() {
                    block.turns.push((y, lines.clone()));
                }
                y += LINE + 8.0;
                pen.figure.ties.push((usize::MAX, usize::MAX));
            }
            Step::Close => {
                y += 14.0;
                closed.extend(open.pop().map(|block| (block, y)));
                pen.figure.ties.push((usize::MAX, usize::MAX));
            }
        }
    }
    y += 6.0;
    while let Some(block) = open.pop() {
        closed.push((block, y));
        y += 8.0;
    }
    let mut frames = Vec::new();
    for (block, bottom) in closed {
        frames.push(frame(&mut pen, &block, bottom));
    }
    let bottom = y + 14.0;
    let mut figure = pen.figure;
    let mut marks = Vec::new();
    std::mem::swap(&mut marks, &mut figure.marks);
    for (area, turns) in frames {
        figure.put(
            Part::Plain,
            Shape::Box {
                area,
                radius: 6.0,
                fill: None,
                edge: Some(Ink::Hairline),
                dashed: false,
            },
        );
        for y in turns {
            figure.put(
                Part::Plain,
                rule(
                    Point::new(area.x, y),
                    Point::new(area.right(), y),
                    Ink::Edge,
                    true,
                ),
            );
        }
    }
    for (ix, x) in columns.x.iter().enumerate() {
        for (from, to) in free(&pen.breaks, *x, columns.head, bottom) {
            let shape = rule(Point::new(*x, from), Point::new(*x, to), Ink::Edge, false);
            figure.put(Part::Node(ix), shape);
        }
    }
    figure.marks.extend(marks);
    for (ix, actor) in sequence.actors.iter().enumerate() {
        name(&mut figure, columns, ix, actor);
    }
    figure.height = bottom;
    let widest = figure.marks.iter().filter_map(|mark| match &mark.shape {
        Shape::Box { area, .. } => Some(area.right()),
        _ => None,
    });
    figure.width = widest.fold(figure.width, f32::max);
    figure
}
