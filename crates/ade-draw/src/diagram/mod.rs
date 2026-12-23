mod node;
mod paint;
mod sound;

pub(crate) use paint::head;

use crate::figure::{Face, Figure};
use crate::graph::{Care, Extent, Gaps, Item, Laid, Link, Pen, Plan, Room, lay};
use crate::model::{Diagram, Direction, Heads, Look};
use crate::ruler::{Ruler, wrap};
use node::{Written, written};
use paint::paint;
use sound::{is_empty, sound};

const PAD: f32 = 12.0;
const TITLE: f32 = 30.0;
const PEN: f32 = 16.0;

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
                heads: (
                    matches!(edge.heads, Heads::Start | Heads::Both),
                    matches!(edge.heads, Heads::End | Heads::Both),
                ),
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
