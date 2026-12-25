use gpui_kit::{Bounds, Pixels, Point, Window, fill, size};

use super::Ink;
use super::shape::{Frame, Stance};

const PUPIL: (f32, f32) = (316.0, 200.0);
const WIDE: f32 = 30.0;
const HIDDEN: f32 = 0.7;

pub(super) fn asks(origin: Point<Pixels>, side: Pixels, ink: Ink, lid: f32, window: &mut Window) {
    let frame = Frame::new(origin, side, Stance::default());
    let lid = lid.clamp(0.0, 1.0);
    if let Some(head) = frame.watching_head(lid) {
        window.paint_path(head, ink.body);
    }
    if lid >= HIDDEN {
        return;
    }
    let (wide, tall) = (frame.long(WIDE), frame.long(WIDE * (1.0 - lid)));
    let top = frame.level((PUPIL.0 - WIDE, PUPIL.1 - WIDE));
    let pupil = Bounds::new(top, size(wide * 2.0, tall * 2.0));
    window.paint_quad(fill(pupil, ink.body).corner_radii(tall));
}
