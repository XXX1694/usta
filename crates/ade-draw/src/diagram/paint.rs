use super::{PAD, TITLE, Try, is_empty, node};
use crate::figure::{Align, Face, Figure, Ink, Part, Shape};
use crate::model::{Diagram, Direction, Heads};
use crate::ruler::{Ruler, fitted};
use crate::shape::{Area, Point};

const RADIUS: f32 = 8.0;
const BEND: f32 = 7.0;

pub(super) fn paint(diagram: &Diagram, tried: &Try, ruler: &dyn Ruler) -> Figure {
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
                radius: RADIUS,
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
        node::draw(&mut figure, ix, node, &tried.nodes[ix], area);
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
