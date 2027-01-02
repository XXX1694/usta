use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{App, Pixels, ScrollHandle, canvas, point};

use crate::demo;
use crate::focus::scrolled_to;
use crate::theme::layout;

#[derive(Clone, Copy, Default)]
struct Lead {
    end: Option<Pixels>,
    left_at: Pixels,
    is_let_go: bool,
}

impl Lead {
    fn seen(self, scroll: &ScrollHandle) -> Self {
        let went = (scroll.offset().y - self.left_at).abs();
        Self {
            is_let_go: self.is_let_go || went > layout::HAIRLINE,
            ..self
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Led(Rc<Cell<Lead>>);

impl Led {
    pub(super) fn to_the_queue(
        &self,
        scroll: &ScrollHandle,
        cx: &App,
    ) -> Option<impl IntoElement + use<>> {
        if !demo::tells_of_the_queue(cx) {
            let lead = self.0.take().seen(scroll);
            if lead.end.is_some() && !lead.is_let_go {
                scroll.set_offset(point(Pixels::ZERO, Pixels::ZERO));
            }
            return None;
        }
        let (led, scroll) = (Rc::clone(&self.0), scroll.clone());
        let leads = canvas(
            move |lane, window, cx| {
                let end = Some((lane.bottom() - scroll.offset().y).round());
                let mut lead = led.get().seen(&scroll);
                if !lead.is_let_go && lead.end != end {
                    scrolled_to(&scroll, lane, window, cx);
                    lead.left_at = scroll.offset().y;
                }
                led.set(Lead { end, ..lead });
            },
            |_, (), _, _| {},
        );
        Some(leads.absolute().inset_0())
    }
}
