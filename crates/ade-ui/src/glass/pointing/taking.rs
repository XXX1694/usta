use std::sync::Arc;
use std::time::Duration;

use ade_devices::Sketch;
use ade_devices::live::Picture;
use gpui_kit::Context;

use super::{Pick, Pointed, Pointing, TakesOff, face};
use crate::tokens::cursor::pointing as shape;

const TIMES: usize = 3;

pub(super) struct Taking {
    at: usize,
    sketch: Arc<Sketch>,
    picture: Arc<Picture>,
    left: usize,
}

impl Pointing {
    pub(super) fn is_taking(&self) -> bool {
        self.taking.is_some()
    }

    pub(super) fn picks(&mut self, at: usize, cx: &mut Context<Self>) {
        if !self.is_taking() {
            self.has_moved = false;
            self.takes(at, TIMES, cx);
        }
    }

    fn takes(&mut self, at: usize, left: usize, cx: &mut Context<Self>) {
        let picture = self.live.pictures().borrow().clone();
        let Some((sketch, picture)) = self.sketch.clone().zip(picture) else {
            return;
        };
        self.frames(Some(at), cx);
        self.taking = Some(Taking {
            at,
            sketch,
            picture,
            left: left - 1,
        });
        self.reading = None;
        self.read_after(Duration::ZERO, cx);
        cx.notify();
    }

    pub(super) fn has_read_again(&mut self, taking: Taking, moved: bool, cx: &mut Context<Self>) {
        let Some(now) = self.sketch.clone() else {
            return;
        };
        let stands = taking.sketch.stands_still_in(&now, taking.at);
        let is_the_last_try = taking.left == 0;
        let may_be_given = !moved || (is_the_last_try && now.hides_nothing());
        if let Some(at) = stands.filter(|_| may_be_given) {
            return self.gives(at, now, taking.picture, cx);
        }
        match taking.sketch.found_again_in(&now, taking.at) {
            Some(at) if !is_the_last_try => self.takes(at, taking.left, cx),
            _ => self.has_lost_it(moved, cx),
        }
    }

    fn has_lost_it(&mut self, moved: bool, cx: &mut Context<Self>) {
        self.has_moved = true;
        self.framed = None;
        if moved {
            self.sketch = None;
            self.read_after(shape::LOOKS_AGAIN, cx);
        } else {
            self.follows_the_pointer(cx);
        }
    }

    fn gives(
        &mut self,
        at: usize,
        sketch: Arc<Sketch>,
        picture: Arc<Picture>,
        cx: &mut Context<Self>,
    ) {
        let frame = sketch.frame_of(at, picture.shown_size());
        let from = self.laid.get().zip(frame);
        cx.emit(Pointed::At(Pick {
            from: from.map(|(laid, area)| face::cut_out(&laid, area)),
            sketch,
            at,
            picture,
        }));
        self.ends_with(Some(TakesOff::default()), cx);
    }
}
