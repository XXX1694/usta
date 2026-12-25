use gpui_kit::{Bounds, ContentMask, Pixels, Point, Window};

use super::Ink;
use super::shape::{Frame, Stance};

const EMPTY: f32 = 460.0;
const TALL: f32 = 400.0;
const LEFT: f32 = 0.0;
const RIGHT: f32 = 540.0;
const FOOT: f32 = 480.0;
const BORDER: f32 = 40.0;
const RAIL: f32 = 0.55;
const LONG: f32 = 0.15;

pub(super) fn checks(
    origin: Point<Pixels>,
    side: Pixels,
    ink: Ink,
    (light, done): (Option<f32>, f32),
    window: &mut Window,
) {
    let frame = Frame::new(origin, side, Stance::default());
    let done = done.clamp(0.0, 1.0);
    if done > 0.0 {
        let top = frame.level((LEFT, EMPTY - TALL * done));
        let bounds = Bounds::from_corners(top, frame.level((RIGHT, FOOT)));
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if let Some(head) = frame.whole_head() {
                window.paint_path(head, ink.body);
            }
        });
    }
    let rail = match light {
        Some(_) => ink.body.opacity(RAIL),
        None => ink.body,
    };
    if let Some(border) = frame.border(BORDER) {
        window.paint_path(border, rail);
    }
    if let Some(run) = light.and_then(|at| frame.run(at, LONG, BORDER)) {
        window.paint_path(run, ink.spark);
    }
}
