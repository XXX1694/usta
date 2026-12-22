use crate::diagram::head;
use crate::figure::{Align, Face, Figure, Ink, Part, Shape};
use crate::model::{Actor, Sequence, Step};
use crate::ruler::{Ruler, fitted, wrap};
use crate::shape::{Area, Point};

const PAD: f32 = 12.0;
const SIGN: f32 = 16.0;
const BOX: f32 = 36.0;
const APART: f32 = 20.0;
const LINE: f32 = 16.0;
const TURN: f32 = 26.0;
const DROP: f32 = 16.0;
const ACROSS: [f32; 4] = [168.0, 128.0, 100.0, 76.0];
const INDENT: f32 = 10.0;

struct Columns {
    x: Vec<f32>,
    half: Vec<f32>,
    names: Vec<String>,
    texts: Vec<Vec<String>>,
    width: f32,
}

pub fn figure(sequence: &Sequence, room: f32, ruler: &dyn Ruler) -> Figure {
    if sequence.actors.is_empty() {
        return Figure::default();
    }
    let mut columns = columns(sequence, ACROSS[0], room, ruler);
    for across in &ACROSS[1..] {
        if columns.width <= room {
            break;
        }
        columns = self::columns(sequence, *across, room, ruler);
    }
    paint(sequence, &columns, ruler)
}

fn text_of(step: &Step) -> &str {
    match step {
        Step::Message { text, .. }
        | Step::Note { text, .. }
        | Step::Open { text, .. }
        | Step::Else { text } => text,
        Step::Close => "",
    }
}

fn columns(sequence: &Sequence, across: f32, room: f32, ruler: &dyn Ruler) -> Columns {
    let names: Vec<String> = sequence
        .actors
        .iter()
        .map(|actor| fitted(&actor.name, Face::Name, across, ruler))
        .collect();
    let half: Vec<f32> = sequence
        .actors
        .iter()
        .zip(&names)
        .map(|(actor, name)| {
            let sign = if actor.kind.is_some() {
                SIGN + 8.0
            } else {
                0.0
            };
            ((ruler.width(name, Face::Name) + sign) / 2.0 + PAD)
                .ceil()
                .max(28.0)
        })
        .collect();
    let texts: Vec<Vec<String>> = sequence
        .steps
        .iter()
        .map(|step| {
            let far = match step {
                Step::Message { from, to, .. } | Step::Note { from, to, .. } => from.abs_diff(*to),
                _ => 1,
            };
            wrap(
                text_of(step),
                Face::Label,
                across * far.max(1) as f32,
                3,
                ruler,
            )
        })
        .collect();
    let widest = |ix: usize| {
        let lines = texts[ix].iter().map(|line| ruler.width(line, Face::Label));
        lines.fold(0.0, f32::max)
    };
    let count = names.len();
    let mut x = vec![0.0f32; count];
    x[0] = half[0];
    let mut edge = 0.0f32;
    for column in 0..count {
        if column > 0 {
            x[column] = x[column].max(x[column - 1] + half[column - 1] + APART + half[column]);
        }
        for (ix, step) in sequence.steps.iter().enumerate() {
            let wide = widest(ix);
            match step {
                Step::Message { from, to, .. } if from == to && *from == column => {
                    let reach = x[column] + TURN + 8.0 + wide;
                    match x.get_mut(column + 1) {
                        Some(next) => *next = next.max(reach + 8.0),
                        None => edge = edge.max(reach),
                    }
                }
                Step::Message { from, to, .. } if *from.min(to) == column => {
                    let far = *from.max(to);
                    x[far] = x[far].max(x[column] + wide + 24.0);
                }
                Step::Note { from, to, .. } if *from.min(to) == column => {
                    let far = *from.max(to);
                    let need = wide + PAD * 2.0;
                    if far > column {
                        x[far] = x[far].max(x[column] + need - 40.0);
                        continue;
                    }
                    if column == 0 {
                        x[0] = x[0].max(need / 2.0);
                    } else {
                        x[column] = x[column].max(x[column - 1] + 10.0 + need / 2.0);
                    }
                    let reach = x[column] + need / 2.0;
                    match x.get_mut(column + 1) {
                        Some(next) => *next = next.max(reach + 10.0),
                        None => edge = edge.max(reach),
                    }
                }
                _ => {}
            }
        }
    }
    let width = edge.max(x[count - 1] + half[count - 1]);
    let widest = x
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(0.0, f32::max);
    let (first, last) = (x[0], x[count - 1]);
    let more = first + widest * (count - 1) as f32 - last;
    let is_even = width + more <= room;
    if is_even {
        for (ix, x) in x.iter_mut().enumerate() {
            *x = first + widest * ix as f32;
        }
    }
    let x: Vec<f32> = x.into_iter().map(f32::round).collect();
    Columns {
        width: if is_even { width + more } else { width }.ceil(),
        x,
        half,
        names,
        texts,
    }
}

struct Block {
    top: f32,
    word: String,
    label: Vec<String>,
    turns: Vec<(f32, Vec<String>)>,
    low: f32,
    high: f32,
    inner: usize,
}

struct Pen<'a> {
    figure: Figure,
    columns: &'a Columns,
    ruler: &'a dyn Ruler,
    breaks: Vec<(f32, f32, f32, f32)>,
}

impl Pen<'_> {
    fn write(&mut self, part: Part, lines: &[String], centre: Point, ink: Ink) {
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

    fn keep_free(&mut self, left: f32, right: f32, top: f32, bottom: f32) {
        self.breaks.push((left, right, top, bottom));
    }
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
    let mut y = BOX + 10.0;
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
        for (from, to) in free(&pen.breaks, *x, BOX, bottom) {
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

fn rule(from: Point, to: Point, ink: Ink, dashed: bool) -> Shape {
    Shape::Line {
        points: vec![from, to],
        radius: 0.0,
        ink,
        width: 1.0,
        dashed,
        gap: None,
    }
}

fn arrow(figure: &mut Figure, part: Part, (from, to, y): (f32, f32, f32), ink: Ink, reply: bool) {
    let (from, to) = (Point::new(from, y), Point::new(to, y));
    figure.put(part, rule(from, to, ink, reply));
    head(figure, part, from, to, ink);
}

fn turned(pen: &mut Pen<'_>, part: Part, (x, y): (f32, f32), lines: &[String], ink: Ink) -> f32 {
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

fn note(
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

fn frame(pen: &mut Pen<'_>, block: &Block, bottom: f32) -> (Area, Vec<f32>) {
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

fn free(breaks: &[(f32, f32, f32, f32)], x: f32, top: f32, bottom: f32) -> Vec<(f32, f32)> {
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

fn name(figure: &mut Figure, columns: &Columns, ix: usize, actor: &Actor) {
    let part = Part::Node(ix);
    let half = columns.half[ix];
    let area = Area::new(columns.x[ix] - half, 0.0, half * 2.0, BOX);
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
