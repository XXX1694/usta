use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use ade_devices::live::Area;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Window};

use super::{Pointing, face, shape};
use crate::motion::now;
use crate::tokens::motion::WORDS_GO;

pub(crate) type TakesOff = Rc<Cell<Option<Instant>>>;

pub(super) struct Going {
    area: Area,
    is_whole: bool,
    from: Instant,
    with: Option<TakesOff>,
}

impl Going {
    fn share_left(&self, window: &Window, cx: &App) -> f32 {
        let at = now(cx);
        let since = match &self.with {
            Some(with) => with.get(),
            None => Some(self.from),
        };
        let gone = match since {
            None if at.saturating_duration_since(self.from) < shape::WAITS_FOR_THE_FLIGHT => 0.,
            None => 1.,
            Some(since) => {
                let passed = at.saturating_duration_since(since);
                (passed.as_secs_f32() / WORDS_GO.as_secs_f32()).min(1.)
            }
        };
        if gone < 1. {
            window.request_animation_frame();
        }
        1. - gone
    }
}

impl Pointing {
    pub(super) fn goes_dark(&mut self, with: Option<TakesOff>, cx: &App) {
        let is_whole = self.framed.as_ref().is_some_and(|framed| framed.at == 0);
        let area = self.framed_area(now(cx), true);
        self.going = area.filter(|_| !cx.reduce_motion()).map(|area| Going {
            area,
            is_whole,
            from: now(cx),
            with,
        });
    }

    pub(crate) fn goes_with(&mut self, flight: Option<TakesOff>, cx: &mut Context<Self>) {
        if let Some(going) = &mut self.going {
            going.with = flight;
            going.from = now(cx);
            cx.notify();
        }
    }

    pub(super) fn last_shade(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let going = self.going.as_ref()?;
        let shown = going.share_left(window, cx);
        if shown <= 0. {
            self.going = None;
            return None;
        }
        let (area, is_whole) = (going.area, going.is_whole);
        let picture = self.shaded(Some(area), is_whole, face::Inks::of(shown, cx));
        Some(picture.into_any_element())
    }
}
