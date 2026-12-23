#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_draw::{
    Area, Diagram, Direction, Edge, Figure, Frame, Guess, Heads, Look, Node, Part, Point, Ruler,
    Shape, diagram,
};

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap()
    }

    fn chance(&mut self, of_ten: usize) -> bool {
        self.roll(10) < of_ten
    }
}

const NAMES: [&str; 10] = [
    "API",
    "База данных заказов",
    "Queue",
    "Проверка прав доступа пользователя",
    "Worker",
    "S3",
    "Согласование с руководителем",
    "Клиент",
    "Payment gateway",
    "Очередь уведомлений",
];
const LABELS: [&str; 6] = ["", "", "", "да", "не хватает документов", "HTTP"];

fn random(seed: u64) -> Diagram {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..8 {
        dice.roll(2);
    }
    let count = 2 + dice.roll(13);
    let groups = if dice.chance(5) { dice.roll(4) } else { 0 };
    let nodes = (0..count)
        .map(|ix| Node {
            name: format!("{} {ix}", NAMES[dice.roll(NAMES.len())]),
            note: if dice.chance(3) {
                "одна строка"
            } else {
                ""
            }
            .to_owned(),
            group: (groups > 0 && dice.chance(7)).then(|| dice.roll(groups.max(1))),
            look: if dice.chance(1) {
                Look::Start
            } else {
                Look::Plain
            },
            ..Node::default()
        })
        .collect();
    let mut edges: Vec<Edge> = (0..count + dice.roll(count))
        .map(|_| Edge {
            from: dice.roll(count),
            to: dice.roll(count),
            label: LABELS[dice.roll(LABELS.len())].to_owned(),
            heads: match dice.roll(10) {
                0 | 1 => Heads::Both,
                2 => Heads::Neither,
                _ => Heads::End,
            },
            ..Edge::default()
        })
        .collect();
    let mut turned = std::collections::HashSet::new();
    edges.retain(|edge| edge.from != edge.to || turned.insert(edge.from));
    let frames = (0..groups)
        .map(|ix| Frame {
            name: format!("Группа {ix}"),
            parent: (ix == 2 && dice.chance(5)).then_some(0),
        })
        .collect();
    Diagram {
        direction: [None, Some(Direction::Down), Some(Direction::Right)][dice.roll(3)],
        nodes,
        edges,
        groups: frames,
        ..Diagram::default()
    }
}

struct Seen {
    nodes: Vec<Area>,
    groups: Vec<(usize, Area)>,
    legs: Vec<(usize, Point, Point)>,
    labels: Vec<(usize, Area)>,
    tips: Vec<(usize, Point)>,
    names: Vec<(usize, Area)>,
}

fn seen(figure: &Figure) -> Seen {
    let mut seen = Seen {
        nodes: Vec::new(),
        groups: Vec::new(),
        legs: Vec::new(),
        labels: Vec::new(),
        tips: Vec::new(),
        names: Vec::new(),
    };
    for (part, area) in &figure.spots {
        match part {
            Part::Node(_) => seen.nodes.push(*area),
            Part::Group(ix) => seen.groups.push((*ix, *area)),
            _ => {}
        }
    }
    for mark in &figure.marks {
        if let (Part::Group(ix), Shape::Text { at, text, face, .. }) = (mark.part, &mark.shape) {
            let wide = Guess.width(text, *face);
            let middle = Point::new(at.x + wide / 2.0, at.y);
            let area = Area::around(middle, wide, face.size());
            seen.names.push((ix, area));
        }
        let Part::Edge(ix) = mark.part else {
            continue;
        };
        match &mark.shape {
            Shape::Line { points, .. } => {
                seen.legs
                    .extend(points.windows(2).map(|pair| (ix, pair[0], pair[1])));
            }
            Shape::Text { at, text, face, .. } => {
                let area = Area::around(*at, Guess.width(text, *face), face.size());
                seen.labels.push((ix, area));
            }
            Shape::Head { tip, .. } => seen.tips.push((ix, *tip)),
            _ => {}
        }
    }
    seen
}

fn faults(diagram: &Diagram, figure: &Figure) -> Vec<String> {
    let seen = seen(figure);
    let mut faults = Vec::new();
    let mut say = |fault: String| faults.push(fault);
    for (ix, one) in seen.nodes.iter().enumerate() {
        for (at, other) in seen.nodes.iter().enumerate().skip(ix + 1) {
            if one.grown(3.0).meets(other) {
                say(format!("node {ix} touches node {at}"));
            }
        }
        for (edge, from, to) in &seen.legs {
            if one.grown(-1.0).is_cut_by(*from, *to) {
                say(format!("edge {edge} runs through node {ix}"));
            }
        }
        for (edge, label) in &seen.labels {
            if one.meets(label) {
                say(format!("the label of edge {edge} lies on node {ix}"));
            }
        }
    }
    for (place, (edge, label)) in seen.labels.iter().enumerate() {
        for (other, from, to) in &seen.legs {
            if other != edge && label.is_cut_by(*from, *to) {
                say(format!(
                    "edge {other} runs through the label of edge {edge}"
                ));
            }
        }
        for (other, area) in &seen.labels[place + 1..] {
            if other != edge && area.meets(label) {
                say(format!("the labels of edges {edge} and {other} meet"));
            }
        }
        if label.x < -0.5 || label.right() > figure.width + 0.5 {
            say(format!("the label of edge {edge} leaves the drawing"));
        }
    }
    for (group, name) in &seen.names {
        for (edge, from, to) in &seen.legs {
            if name.is_cut_by(*from, *to) {
                say(format!(
                    "edge {edge} runs through the name of group {group}"
                ));
            }
        }
    }
    for (edge, tip) in &seen.tips {
        let tied = &diagram.edges[*edge];
        let on_edge = [tied.from, tied.to].iter().any(|node| {
            let target = &seen.nodes[*node];
            target.grown(0.6).holds(*tip) && !target.grown(-0.6).holds(*tip)
        });
        if !on_edge {
            say(format!("the head of edge {edge} does not meet its node"));
        }
    }
    let inside = |node: usize, group: usize| {
        let mut at = diagram.nodes[node].group;
        while let Some(own) = at {
            if own == group {
                return true;
            }
            at = diagram.groups[own].parent;
        }
        false
    };
    for (group, area) in &seen.groups {
        for (node, own) in seen.nodes.iter().enumerate() {
            let holds = area.x < own.x && own.right() < area.right() && area.y < own.y;
            if inside(node, *group) && !(holds && own.bottom() < area.bottom()) {
                say(format!("node {node} leaves group {group}"));
            }
            if !inside(node, *group) && area.meets(own) {
                say(format!("node {node} stands in group {group}"));
            }
        }
    }
    joined(diagram, &seen, &mut faults);
    faults
}

fn joined(diagram: &Diagram, seen: &Seen, faults: &mut Vec<String>) {
    for (ix, (one, a, b)) in seen.legs.iter().enumerate() {
        for (other, c, d) in &seen.legs[ix + 1..] {
            let (first, second) = (&diagram.edges[*one], &diagram.edges[*other]);
            if one == other || first.from == second.from || first.to == second.to {
                continue;
            }
            let shares = |level: bool| {
                let across = |point: &Point| if level { point.y } else { point.x };
                let along = |point: &Point| if level { point.x } else { point.y };
                let same = [b, c, d]
                    .iter()
                    .all(|end| (across(end) - across(a)).abs() < 1.5);
                let low = along(a).min(along(b)).max(along(c).min(along(d)));
                let high = along(a).max(along(b)).min(along(c).max(along(d)));
                same && high - low > 2.0
            };
            if shares(true) || shares(false) {
                faults.push(format!("edges {one} and {other} lie on one line"));
            }
        }
    }
}

#[test]
fn two_hundred_drawings_keep_every_node_line_and_label_apart() {
    let mut broken = Vec::new();
    for seed in 1..=200 {
        let diagram = random(seed);
        let figure = diagram::figure(&diagram, 600.0, &Guess);
        let faults = faults(&diagram, &figure);
        if !faults.is_empty() {
            broken.push(format!("{seed}: {}", faults.join("; ")));
        }
    }
    assert!(
        broken.is_empty(),
        "{} of 200 are broken\n{}",
        broken.len(),
        broken.join("\n")
    );
}

#[test]
fn the_same_diagram_is_always_drawn_the_same() {
    for seed in [3, 40, 77] {
        let diagram = random(seed);
        let once = diagram::figure(&diagram, 600.0, &Guess);
        assert_eq!(once, diagram::figure(&diagram, 600.0, &Guess));
    }
}
