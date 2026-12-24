use std::collections::HashSet;

use ade_draw::{Area, Figure, Part, Point, Shape};

use crate::tokens::drawing;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Lit {
    parts: Option<HashSet<Part>>,
}

impl Lit {
    pub(super) fn around(figure: &Figure, part: Option<Part>) -> Self {
        let Some(part) = part else {
            return Self::default();
        };
        let mut parts = HashSet::from([part]);
        for (ix, (from, to)) in figure.ties.iter().enumerate() {
            let ends = [Part::Node(*from), Part::Node(*to)];
            let near = match part {
                Part::Node(_) => ends.contains(&part),
                Part::Edge(edge) => edge == ix,
                _ => false,
            };
            if near {
                parts.insert(Part::Edge(ix));
                parts.extend(ends);
            }
        }
        if let Part::Group(_) = part {
            let area = figure.spots.iter().find(|(known, _)| *known == part);
            for (inner, own) in &figure.spots {
                if area.is_some_and(|(_, area)| area.holds(own.centre())) {
                    parts.insert(*inner);
                }
            }
            for (ix, (from, to)) in figure.ties.iter().enumerate() {
                if [from, to]
                    .iter()
                    .any(|end| parts.contains(&Part::Node(**end)))
                {
                    parts.insert(Part::Edge(ix));
                }
            }
        }
        Self { parts: Some(parts) }
    }

    pub(super) fn share(&self, part: Part, back: f32) -> f32 {
        let Some(parts) = &self.parts else {
            return 1.0;
        };
        if parts.contains(&part) || matches!(part, Part::Plain) {
            1.0
        } else {
            back
        }
    }
}

pub(super) fn part_at(figure: &Figure, at: Point) -> Option<Part> {
    let spot = |is_node: bool| {
        figure
            .spots
            .iter()
            .rev()
            .find(|(part, area)| matches!(part, Part::Node(_)) == is_node && area.holds(at))
            .map(|(part, _)| *part)
    };
    spot(true)
        .or_else(|| line_at(figure, at))
        .or_else(|| spot(false))
}

fn line_at(figure: &Figure, at: Point) -> Option<Part> {
    let near = Area::around(at, drawing::NEAR_LINE * 2.0, drawing::NEAR_LINE * 2.0);
    figure.marks.iter().find_map(|mark| {
        let Part::Edge(_) = mark.part else {
            return None;
        };
        let hit = match &mark.shape {
            Shape::Line { points, .. } => points
                .windows(2)
                .any(|pair| near.is_cut_by(pair[0], pair[1])),
            _ => false,
        };
        hit.then_some(mark.part)
    })
}

pub(super) fn stop_at(figure: &Figure, at: Point) -> Option<usize> {
    let holding = figure
        .stops
        .iter()
        .enumerate()
        .filter(|(_, stop)| stop.area.holds(at));
    holding
        .min_by(|(_, one), (_, other)| {
            let far = |stop: &ade_draw::Stop| stop.area.centre().from(at);
            far(one).total_cmp(&far(other))
        })
        .map(|(ix, _)| ix)
}

#[cfg(test)]
mod tests {
    use ade_draw::{Diagram, Direction, Edge, Guess, Node, diagram};

    use super::*;

    fn figure() -> Figure {
        let node = |name: &str| Node {
            name: name.to_owned(),
            ..Node::default()
        };
        let edge = |from, to| Edge {
            from,
            to,
            ..Edge::default()
        };
        let read = Diagram {
            direction: Some(Direction::Down),
            nodes: ["A", "B", "C", "D"].map(node).into(),
            edges: vec![edge(0, 1), edge(1, 2), edge(2, 3)],
            ..Diagram::default()
        };
        diagram::figure(&read, 600.0, &Guess)
    }

    #[test]
    fn a_node_keeps_its_lines_and_neighbours_bright() {
        let figure = figure();
        let lit = Lit::around(&figure, Some(Part::Node(1)));
        for part in [
            Part::Node(0),
            Part::Node(1),
            Part::Node(2),
            Part::Edge(0),
            Part::Edge(1),
        ] {
            assert_eq!(lit.share(part, 0.26), 1.0, "{part:?}");
        }
        assert!(lit.share(Part::Node(3), 0.26) < 0.5 && lit.share(Part::Edge(2), 0.26) < 0.5);
        assert_eq!(Lit::around(&figure, None).share(Part::Node(3), 0.26), 1.0);
    }

    #[test]
    fn the_pointer_finds_a_node_and_a_line_beside_it() {
        let figure = figure();
        let (_, first) = figure.spots[0];
        assert_eq!(part_at(&figure, first.centre()), Some(Part::Node(0)));
        let below = Point::new(first.centre().x + 4.0, first.bottom() + 12.0);
        assert_eq!(part_at(&figure, below), Some(Part::Edge(0)));
        let far = Point::new(first.centre().x + 40.0, first.bottom() + 12.0);
        assert_eq!(part_at(&figure, far), None);
    }
}
