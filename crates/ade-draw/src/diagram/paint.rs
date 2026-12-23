use super::{PAD, TITLE, Try, is_empty, node};
use crate::figure::{Align, Face, Figure, Ink, Part, Shape};
use crate::model::{Diagram, Direction, Heads};
use crate::ruler::{Ruler, fitted};
use crate::shape::{Area, Point};

const RADIUS: f32 = 8.0;
const BEND: f32 = 7.0;
const NAME_AIR: f32 = 9.0;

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
    let mut shown = Vec::new();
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
        figure.spots.push((Part::Group(pen), area));
        shown.push((pen, area));
    }
    let routes: Vec<Vec<Point>> = tried
        .laid
        .routes
        .iter()
        .map(|route| route.points.iter().map(point).collect())
        .collect();
    for (pen, area) in shown {
        name(
            &mut figure,
            (pen, &diagram.groups[pen].name),
            area,
            &routes,
            ruler,
        );
    }
    let (last, first): (Vec<usize>, Vec<usize>) =
        (0..diagram.edges.len()).partition(|ix| diagram.edges[*ix].matters);
    for ix in first.into_iter().chain(last) {
        let edge = &diagram.edges[ix];
        let route = &tried.laid.routes[ix];
        let points = &routes[ix];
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
    }
    let ties = diagram.edges.iter().zip(&routes);
    figure.ties = ties
        .filter(|(_, points)| points.len() > 1)
        .map(|(edge, _)| (edge.from, edge.to))
        .collect();
    for (ix, node) in diagram.nodes.iter().enumerate() {
        let area = area(&tried.laid.items[ix]);
        node::draw(&mut figure, ix, node, &tried.nodes[ix], area);
        figure.spots.push((Part::Node(ix), area));
    }
    debug_assert_eq!(tried.plan.items.len(), diagram.nodes.len());
    figure
}

fn name(
    figure: &mut Figure,
    (pen, name): (usize, &str),
    area: Area,
    routes: &[Vec<Point>],
    ruler: &dyn Ruler,
) {
    let row = Area::new(area.x, area.y + 2.0, area.width, TITLE - 4.0);
    let (start, end) = (area.x + PAD + 2.0, area.right() - PAD + 2.0);
    let mut crossed: Vec<(f32, f32)> = routes
        .iter()
        .flat_map(|points| points.windows(2))
        .filter(|leg| row.is_cut_by(leg[0], leg[1]))
        .map(|leg| {
            let (low, high) = (leg[0].x.min(leg[1].x), leg[0].x.max(leg[1].x));
            (low - NAME_AIR, high + NAME_AIR)
        })
        .collect();
    crossed.sort_by(|one, other| one.0.total_cmp(&other.0));
    let mut free = Vec::new();
    let mut from = start;
    for (low, high) in crossed {
        free.push((from, low.min(end)));
        from = from.max(high);
    }
    free.push((from, end));
    let wide = ruler.width(name, Face::Group);
    let widest = || {
        let wider = |one: &&(f32, f32), other: &&(f32, f32)| {
            (one.1 - one.0).total_cmp(&(other.1 - other.0))
        };
        free.iter().max_by(wider)
    };
    let fits = |place: &&(f32, f32)| place.1 - place.0 >= wide;
    let (x, right) = free
        .iter()
        .find(fits)
        .or_else(widest)
        .copied()
        .unwrap_or((start, end));
    let title = fitted(name, Face::Group, right - x, ruler);
    let at = Point::new(x, area.y + TITLE / 2.0 + 1.0);
    let part = Part::Group(pen);
    figure.write(part, at, &title, Face::Group, Ink::Quiet, Align::Start);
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
