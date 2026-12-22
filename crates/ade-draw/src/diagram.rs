use crate::figure::{Align, Face, Figure, Ink, Part, Shape};
use crate::graph::{Care, Extent, Gaps, Item, Laid, Link, Pen, Plan, Room, lay};
use crate::model::{Diagram, Direction, Edge, Heads, Look, Node};
use crate::ruler::{Ruler, fitted, wrap};
use crate::shape::{Area, Point};

const PAD: f32 = 12.0;
const SIGN: f32 = 16.0;
const SIGN_GAP: f32 = 8.0;
const LEAST: f32 = 56.0;
const RADIUS: f32 = 6.0;
const BEND: f32 = 7.0;
const TITLE: f32 = 30.0;
const PEN: f32 = 16.0;
const DOT: f32 = 6.0;
const HEADS: f32 = 7.0;

#[derive(Clone, Copy)]
struct Measure {
    name: f32,
    lines: usize,
    label: f32,
    gap: f32,
}

const EASY: Measure = Measure {
    name: 176.0,
    lines: 2,
    label: 132.0,
    gap: 24.0,
};
const TIGHT: Measure = Measure {
    name: 116.0,
    lines: 3,
    label: 92.0,
    gap: 16.0,
};

const TRIES: [(Measure, f32); 5] = [
    (EASY, 1.0),
    (EASY, 0.75),
    (TIGHT, 1.0),
    (TIGHT, 0.8),
    (TIGHT, 0.6),
];

const FINISHED: usize = 2;

struct Written {
    names: Vec<String>,
    notes: Vec<String>,
    lines: Vec<String>,
    area: Extent,
}

struct Try {
    plan: Plan,
    laid: Laid,
    direction: Direction,
    nodes: Vec<Written>,
    labels: Vec<Vec<String>>,
}

impl Try {
    fn width(&self) -> f32 {
        match self.direction {
            Direction::Down => self.laid.across,
            Direction::Right => self.laid.along,
        }
    }

    fn height(&self) -> f32 {
        match self.direction {
            Direction::Down => self.laid.along,
            Direction::Right => self.laid.across,
        }
    }

    fn cost(&self, room: f32) -> f32 {
        let over = (self.width() - room).max(0.0);
        let laid = &self.laid;
        self.height()
            + over * 6.0
            + laid.crossings as f32 * 70.0
            + laid.bends as f32 * 5.0
            + laid.folds as f32 * 60.0
    }
}

pub fn figure(diagram: &Diagram, room: f32, ruler: &dyn Ruler) -> Figure {
    let diagram = &sound(diagram);
    let directions = match diagram.direction {
        Some(Direction::Down) => vec![Direction::Down],
        Some(Direction::Right) => vec![Direction::Right, Direction::Down],
        None => vec![Direction::Down, Direction::Right],
    };
    let mut tries: Vec<(f32, Try)> = Vec::new();
    for direction in directions {
        for (measure, share) in TRIES {
            let tried = attempt(diagram, room * share, direction, measure, ruler);
            let fits = tried.width() <= room;
            tries.push((wished(diagram, &tried, measure, room), tried));
            if fits {
                break;
            }
        }
    }
    tries.sort_by(|one, other| one.0.total_cmp(&other.0));
    let finished = tries.into_iter().take(FINISHED).map(|(rough, mut tried)| {
        let before = tried.cost(room);
        tried.laid = lay(&tried.plan, Care::Fine);
        (rough - before + tried.cost(room), tried)
    });
    finished
        .min_by(|one, other| one.0.total_cmp(&other.0))
        .map(|(_, tried)| paint(diagram, &tried, ruler))
        .unwrap_or_default()
}

fn sound(diagram: &Diagram) -> Diagram {
    let mut sound = diagram.clone();
    for (ix, node) in sound.nodes.iter_mut().enumerate() {
        let leaves = diagram.edges.iter().any(|edge| edge.from == ix);
        let comes = diagram.edges.iter().any(|edge| edge.to == ix);
        let name = match node.look {
            Look::Start if comes => "Start",
            Look::End if leaves => "End",
            _ => continue,
        };
        node.look = Look::Round;
        if node.name.is_empty() {
            node.name = name.to_owned();
        }
    }
    let mut turns: Vec<Option<usize>> = vec![None; sound.nodes.len()];
    let mut kept: Vec<Edge> = Vec::with_capacity(sound.edges.len());
    for edge in sound.edges {
        if edge.from != edge.to {
            kept.push(edge);
        } else if let Some(first) = turns[edge.from] {
            if !edge.label.is_empty() {
                let label = &mut kept[first].label;
                let comma = if label.is_empty() { "" } else { ", " };
                *label = format!("{label}{comma}{}", edge.label);
            }
        } else {
            turns[edge.from] = Some(kept.len());
            kept.push(edge);
        }
    }
    sound.edges = kept;
    sound
}

fn is_empty(diagram: &Diagram, pen: usize) -> bool {
    !diagram.nodes.iter().any(|node| {
        let mut at = node.group;
        while let Some(own) = at {
            if own == pen {
                return true;
            }
            at = diagram.groups[own].parent;
        }
        false
    })
}

fn wished(diagram: &Diagram, tried: &Try, measure: Measure, room: f32) -> f32 {
    let is_asked = diagram.direction == Some(tried.direction);
    let wish = if is_asked { -260.0 } else { 0.0 };
    let narrow = if measure.lines > EASY.lines {
        60.0
    } else {
        0.0
    };
    tried.cost(room) + wish + narrow
}

fn written(node: &Node, measure: Measure, ruler: &dyn Ruler) -> Written {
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

fn attempt(
    diagram: &Diagram,
    room: f32,
    direction: Direction,
    measure: Measure,
    ruler: &dyn Ruler,
) -> Try {
    let nodes: Vec<Written> = diagram
        .nodes
        .iter()
        .map(|node| written(node, measure, ruler))
        .collect();
    let labels: Vec<Vec<String>> = diagram
        .edges
        .iter()
        .map(|edge| wrap(&edge.label, Face::Label, measure.label, 2, ruler))
        .collect();
    let is_down = direction == Direction::Down;
    let turned = |extent: Extent| {
        if is_down {
            extent
        } else {
            Extent {
                across: extent.along,
                along: extent.across,
            }
        }
    };
    let plan = Plan {
        items: diagram
            .nodes
            .iter()
            .zip(&nodes)
            .map(|(node, written)| Item {
                extent: turned(written.area),
                pen: node.group,
                rigid: matches!(node.look, Look::Start | Look::End),
            })
            .collect(),
        pens: diagram
            .groups
            .iter()
            .map(|group| {
                let title = ruler.width(&group.name, Face::Group) + PEN * 2.0;
                Pen {
                    parent: group.parent,
                    room: if is_down {
                        Room {
                            before: PEN,
                            after: PEN,
                            over: TITLE,
                            under: PEN,
                        }
                    } else {
                        Room {
                            before: TITLE,
                            after: PEN,
                            over: PEN,
                            under: PEN,
                        }
                    },
                    least: turned(Extent {
                        across: title,
                        along: 0.0,
                    }),
                }
            })
            .collect(),
        links: diagram
            .edges
            .iter()
            .zip(&labels)
            .map(|(edge, label)| Link {
                from: edge.from,
                to: edge.to,
                label: (!label.is_empty()).then(|| {
                    let wide = label
                        .iter()
                        .map(|line| ruler.width(line, Face::Label))
                        .fold(0.0, f32::max);
                    turned(Extent {
                        across: wide.ceil(),
                        along: label.len() as f32 * Face::Label.line(),
                    })
                }),
                kin: 0,
            })
            .collect(),
        across: if is_down { room } else { 520.0 },
        gaps: Gaps {
            item: if is_down { measure.gap } else { 14.0 },
            lane: 12.0,
            track: 10.0,
            row: 40.0,
            head: 22.0,
            stem: 12.0,
            shaft: 18.0,
        },
    };
    let laid = lay(&plan, Care::Rough);
    Try {
        plan,
        laid,
        direction,
        nodes,
        labels,
    }
}

fn paint(diagram: &Diagram, tried: &Try, ruler: &dyn Ruler) -> Figure {
    let is_down = tried.direction == Direction::Down;
    let area = |area: &Area| if is_down { *area } else { area.turned() };
    let point = |point: &Point| if is_down { *point } else { point.turned() };
    let mut figure = Figure {
        width: tried.width(),
        height: tried.height(),
        ..Figure::default()
    };
    let mut pens: Vec<usize> = (0..diagram.groups.len())
        .filter(|pen| !is_empty(diagram, *pen))
        .collect();
    pens.sort_by_key(|pen| depth(diagram, *pen));
    for pen in pens {
        let area = area(&tried.laid.pens[pen]);
        figure.put(
            Part::Group(pen),
            Shape::Box {
                area,
                radius: RADIUS + 2.0,
                fill: Some(Ink::Inset),
                edge: (depth(diagram, pen) > 0).then_some(Ink::Hairline),
                dashed: false,
            },
        );
        let at = Point::new(area.x + PAD + 2.0, area.y + TITLE / 2.0 + 1.0);
        let title = fitted(
            &diagram.groups[pen].name,
            Face::Group,
            area.width - PAD * 2.0,
            ruler,
        );
        figure.write(
            Part::Group(pen),
            at,
            &title,
            Face::Group,
            Ink::Quiet,
            Align::Start,
        );
        figure.spots.push((Part::Group(pen), area));
    }
    for (ix, edge) in diagram.edges.iter().enumerate() {
        let route = &tried.laid.routes[ix];
        let points: Vec<Point> = route.points.iter().map(point).collect();
        if points.len() < 2 {
            continue;
        }
        let ink = if edge.matters { Ink::Accent } else { Ink::Line };
        let label = route.label.as_ref().map(point);
        let written = &tried.labels[ix];
        let gap = label.map(|at| {
            let wide = written
                .iter()
                .map(|line| ruler.width(line, Face::Label))
                .fold(0.0, f32::max);
            Area::around(
                at,
                wide + 10.0,
                written.len() as f32 * Face::Label.line() + 2.0,
            )
        });
        let part = Part::Edge(ix);
        figure.put(
            part,
            Shape::Line {
                points: points.clone(),
                radius: BEND,
                ink,
                width: 1.0,
                dashed: edge.dashed,
                gap,
            },
        );
        if matches!(edge.heads, Heads::End | Heads::Both) {
            head(
                &mut figure,
                part,
                points[points.len() - 2],
                points[points.len() - 1],
                ink,
            );
        }
        if matches!(edge.heads, Heads::Start | Heads::Both) {
            head(&mut figure, part, points[1], points[0], ink);
        }
        if let Some(at) = label {
            let line = Face::Label.line();
            let top = at.y - line * (written.len() as f32 - 1.0) / 2.0;
            for (row, text) in written.iter().enumerate() {
                let at = Point::new(at.x, top + line * row as f32);
                figure.write(part, at, text, Face::Label, Ink::Quiet, Align::Middle);
            }
        }
        figure.ties.push((edge.from, edge.to));
    }
    for (ix, node) in diagram.nodes.iter().enumerate() {
        let area = area(&tried.laid.items[ix]);
        draw_node(&mut figure, ix, node, &tried.nodes[ix], area);
        figure.spots.push((Part::Node(ix), area));
    }
    debug_assert_eq!(tried.plan.items.len(), diagram.nodes.len());
    figure
}

fn depth(diagram: &Diagram, pen: usize) -> usize {
    let mut depth = 0;
    let mut at = diagram.groups[pen].parent;
    while let Some(pen) = at {
        depth += 1;
        at = diagram.groups[pen].parent;
    }
    depth
}

pub(crate) fn head(figure: &mut Figure, part: Part, from: Point, tip: Point, ink: Ink) {
    figure.put(
        part,
        Shape::Head {
            tip,
            towards: from,
            ink,
        },
    );
}

fn draw_node(figure: &mut Figure, ix: usize, node: &Node, written: &Written, area: Area) {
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
    let reach = HEADS - 1.0;
    Shape::Line {
        points: vec![
            at.moved(0.0, -reach),
            at.moved(reach, 0.0),
            at.moved(0.0, reach),
            at.moved(-reach, 0.0),
            at.moved(0.0, -reach),
        ],
        radius: 0.0,
        ink,
        width: 1.25,
        dashed: false,
        gap: None,
    }
}
