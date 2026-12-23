use super::VIEWPORT;
use crate::live::Area;
use crate::tree::Bounds;

pub(super) fn whole_view() -> Option<Bounds> {
    Some(Bounds {
        x: 0,
        y: 0,
        width: i32::try_from(VIEWPORT.0).ok()?,
        height: i32::try_from(VIEWPORT.1).ok()?,
    })
}

pub(super) fn is_in_sight(area: &Area) -> bool {
    let middle = area.center();
    [middle.x, middle.y]
        .iter()
        .all(|at| (0. ..=1.).contains(at))
}

pub(super) fn area_of(corners: &[f64]) -> Area {
    let side = |from: usize, whole: u32| {
        let along = corners.iter().skip(from).step_by(2);
        let least = along.clone().copied().fold(f64::INFINITY, f64::min);
        let most = along.copied().fold(f64::NEG_INFINITY, f64::max);
        let whole = f64::from(whole);
        ((least / whole) as f32, ((most - least) / whole) as f32)
    };
    let ((left, width), (top, height)) = (side(0, VIEWPORT.0), side(1, VIEWPORT.1));
    Area {
        left,
        top,
        width,
        height,
    }
}
