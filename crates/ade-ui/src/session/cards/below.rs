use std::rc::Rc;

use ade_core::EventId;
use gpui_kit::prelude::*;
use gpui_kit::{App, Window, canvas, point, px};

use super::super::SessionView;
use super::super::island::Part;
use crate::focus::overshoot;

impl SessionView {
    pub(in super::super) fn part_with_the_keyboard(
        &self,
        card: EventId,
        window: &Window,
        cx: &App,
    ) -> Option<Part> {
        let keys = self.cards.options(card)?;
        let mut answers = keys.options.iter();
        let on = answers.position(|answer| answer.is_focused(window));
        let on_the_acts = keys.card.contains_focused(window, cx) && !keys.card.is_focused(window);
        on.map(Part::Answer).or(on_the_acts.then_some(Part::Acts))
    }

    pub(super) fn sight_of(&self, card: EventId, part: Part) -> impl IntoElement + use<> {
        let (sight, rolls) = self.sight_below();
        let (wanted, still_grows) = (sight.wanted.clone(), sight.still_grows.clone());
        let rolls = rolls.clone();
        let rest = self.cards.rest(card).map(Rc::clone);
        canvas(
            move |bounds, window, cx| {
                if wanted.get() != Some(part) {
                    return;
                }
                if !still_grows.get() {
                    wanted.set(None);
                }
                let at = rolls.offset();
                let wished = at.y - overshoot(bounds, rolls.bounds());
                let to = wished.clamp(-rolls.max_offset().y, px(0.));
                if to != at.y {
                    rolls.set_offset(point(at.x, to));
                    if let Some(rest) = &rest {
                        rest.carried(at.y - to);
                    }
                    window.defer(cx, |window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}
