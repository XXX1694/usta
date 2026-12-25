use super::canvas::{HEIGHT, WIDTH, list_on, shown_at, shown_from};
use super::world::Scene;
use super::{POINTS, Screen};
use crate::live::Area;
use crate::sketch::{Sketch, Spot};
use crate::tree::{Bounds, Node};

const CELL: &str = "cell";

fn spot(bounds: Bounds, y: f32, is_a_trip: bool, scene: Scene) -> Option<Spot> {
    let dense = WIDTH as f32 / POINTS.0 as f32;
    let (wide, tall) = match scene.is_turned() {
        true => (HEIGHT as f32, WIDTH as f32),
        false => (WIDTH as f32, HEIGHT as f32),
    };
    let list = list_on(scene.turn);
    let (from, to) = match (is_a_trip, scene.is_turned()) {
        (true, _) => (list.start as f32, list.end as f32),
        (false, true) if scene.screen == Screen::Trips => (0.0, list.start as f32),
        (false, _) => (0.0, tall),
    };
    let top = y.max(from);
    let bottom = (y + bounds.height as f32 * dense).min(to);
    (bottom > top).then(|| {
        Spot::from(Area {
            left: (shown_from(scene) + bounds.x as f32 * dense) / wide,
            top: top / tall,
            width: bounds.width as f32 * dense / wide,
            height: (bottom - top) / tall,
        })
    })
}

pub(super) fn sketch(page: &Node, scene: Scene) -> Sketch {
    if scene.locked {
        return Sketch::of(&Node::new(page.role.as_str()), |_| None);
    }
    let dense = HEIGHT as f32 / POINTS.1 as f32;
    let shown = |element: &Node| {
        let is_a_trip = scene.screen == Screen::Trips && element.role == CELL;
        let bounds = element.bounds.unwrap_or_default();
        let places = shown_at(scene, bounds.y as f32 * dense, is_a_trip).into_iter();
        let element = element.clone();
        places
            .filter_map(move |y| Some((element.clone(), spot(bounds, y, is_a_trip, scene)?)))
            .collect::<Vec<_>>()
    };
    let seen: Vec<(Node, Spot)> = page.children.iter().flat_map(shown).collect();
    let numbered = seen.iter().enumerate().map(|(at, (element, _))| Node {
        reference: format!("{at}"),
        ..element.clone()
    });
    let numbered = Node {
        children: numbered.collect(),
        ..page.clone()
    };
    let spots = |node: &Node| {
        let at: usize = node.reference.parse().ok()?;
        seen.get(at).map(|(_, spot)| spot.clone())
    };
    let sketch = Sketch::of(&numbered, spots);
    sketch.called(|part| {
        let at: usize = part.reference.parse().ok()?;
        seen.get(at).map(|(element, _)| element.reference.clone())
    })
}
