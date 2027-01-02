use std::rc::Rc;

use ade_core::EventId;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, Pixels, Window, canvas, fill, point, px, size,
};

use super::super::SessionView;
use super::super::island::Part;
use crate::focus::overshoot;
use crate::surface::ground_of_what_waits;
use crate::theme::layout;
use crate::tokens::DIM_ALPHA;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Towards {
    First,
    Last,
}

impl SessionView {
    fn answers_in_reach(&self, cx: &App) -> Option<(EventId, Vec<FocusHandle>)> {
        let is_empty = self.composer.read(cx).value().is_empty();
        let asked = self.asked_below_now().filter(|_| is_empty);
        let card = asked.filter(|card| !self.replied.contains(card))?;
        let answers = self.cards.options(card)?.options.clone();
        (!answers.is_empty()).then_some((card, answers))
    }

    pub(in super::super) fn arrows_go_to_the_answers(&self, cx: &App) -> bool {
        self.answers_in_reach(cx).is_some()
    }

    pub(in super::super) fn goes_to_the_answers(
        &mut self,
        towards: Towards,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((_, answers)) = self.answers_in_reach(cx) else {
            return false;
        };
        let at = match towards {
            Towards::First => 0,
            Towards::Last => answers.len() - 1,
        };
        window.focus(&answers[at], cx);
        true
    }

    pub(super) fn takes_a_letter_back(
        &mut self,
        card: EventId,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let stroke = &event.keystroke;
        let is_a_letter = stroke.key.chars().count() == 1;
        let written = stroke.key_char.as_deref();
        let written = written.or(is_a_letter.then_some(stroke.key.as_str()));
        let letter = written.filter(|letter| !letter.trim().is_empty());
        let is_a_digit = |letter: &&str| letter.chars().all(|sign| sign.is_ascii_digit());
        let Some(letter) = letter.filter(|letter| !is_a_digit(letter)) else {
            return false;
        };
        let is_held = stroke.modifiers.modified() || self.replied.contains(&card);
        if is_held || self.asked_below_now() != Some(card) {
            return false;
        }
        let text = format!("{}{letter}", self.composer.read(cx).value());
        self.composer.update(cx, |composer, cx| {
            composer.set_value(text, window, cx);
            composer.focus(window, cx);
        });
        true
    }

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
        let drawn = sight.drawn.clone();
        let rest = self.cards.rest(card).map(Rc::clone);
        canvas(
            move |bounds, window, cx| {
                drawn.borrow_mut().push(bounds);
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
    pub(in super::super) fn ends_on_a_whole_part(&self, cx: &App) -> impl IntoElement + use<> {
        let (sight, rolls) = self.sight_below();
        let (drawn, rolls) = (sight.drawn.clone(), rolls.clone());
        let ground = ground_of_what_waits(cx);
        let line = cx.theme().input.opacity(DIM_ALPHA);
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let seen = rolls.bounds();
                let parts = drawn.take();
                let Some(cut) = cut_by_the_foot(&parts, seen.bottom()) else {
                    return;
                };
                let from = point(seen.left(), cut.top());
                let rest = size(seen.size.width, seen.bottom() - cut.top());
                window.paint_quad(fill(Bounds::new(from, rest), ground));
                let from = point(cut.left(), cut.top());
                let thin = size(cut.size.width, layout::HAIRLINE);
                window.paint_quad(fill(Bounds::new(from, thin), line));
            },
        )
        .absolute()
        .inset_0()
    }
}

fn cut_by_the_foot(parts: &[Bounds<Pixels>], foot: Pixels) -> Option<Bounds<Pixels>> {
    let cut = parts
        .iter()
        .filter(|part| part.top() < foot && part.bottom() > foot + layout::HAIRLINE);
    cut.copied().next()
}
