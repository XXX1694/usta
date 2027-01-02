use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{App, Pixels, ScrollHandle, canvas, point};

use crate::demo;
use crate::focus::scrolled_to;

#[derive(Clone, Default)]
pub(super) struct Led(Rc<Cell<Option<Pixels>>>);

impl Led {
    pub(super) fn to_the_queue(
        &self,
        scroll: &ScrollHandle,
        cx: &App,
    ) -> Option<impl IntoElement + use<>> {
        if !demo::tells_of_the_queue(cx) {
            if self.0.take().is_some() {
                scroll.set_offset(point(Pixels::ZERO, Pixels::ZERO));
            }
            return None;
        }
        let (ends_at, scroll) = (Rc::clone(&self.0), scroll.clone());
        let leads = canvas(
            move |lane, window, cx| {
                let end = Some((lane.bottom() - scroll.offset().y).round());
                if ends_at.replace(end) != end {
                    scrolled_to(&scroll, lane, window, cx);
                }
            },
            |_, (), _, _| {},
        );
        Some(leads.absolute().inset_0())
    }
}
