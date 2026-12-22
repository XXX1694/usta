use crate::aim::Found;
use crate::scenario::Way;

pub(crate) type Spot = (i32, i32);

const MIDDLE: f32 = 0.5;
const EDGE: f32 = 0.08;

pub(crate) fn ends(whole: Spot, way: Way, by: f32, within: Option<&Found>) -> (Spot, Spot) {
    let (width, height) = whole;
    let place = within.and_then(|found| match found {
        Found::Element(node) => node.bounds.map(|bounds| bounds.center()),
        Found::Place(place) => Some(*place),
    });
    let (x, y) = place.unwrap_or((
        (width as f32 * MIDDLE) as i32,
        (height as f32 * MIDDLE) as i32,
    ));
    let along = |middle: i32, side: i32, forward: bool| {
        let half = side as f32 * by / 2.0;
        let sign = if forward { 1.0 } else { -1.0 };
        let kept = |at: f32| at.clamp(side as f32 * EDGE, side as f32 * (1.0 - EDGE)) as i32;
        let middle = middle as f32;
        (kept(middle - sign * half), kept(middle + sign * half))
    };
    match way {
        Way::Left | Way::Right => {
            let (from, to) = along(x, width, way == Way::Right);
            ((from, y), (to, y))
        }
        Way::Up | Way::Down => {
            let (from, to) = along(y, height, way == Way::Down);
            ((x, from), (x, to))
        }
    }
}
