use std::cell::Cell;
use std::rc::Rc;

use ade_core::EventId;
use gpui_kit::component::input::TextareaState;
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Context, Entity, Pixels, canvas};

use crate::session::SessionView;
use crate::tokens::{motion, space};

const MOST_TRIES: u8 = 4;

fn way_into(sight: Bounds<Pixels>, card: Bounds<Pixels>) -> Pixels {
    let (top, bottom) = (sight.top() + space::S3, sight.bottom() - space::S3);
    let above = top - card.top();
    let below = card.bottom() - bottom;
    match above > Pixels::ZERO {
        true => above,
        false => -below.min(-above).max(Pixels::ZERO),
    }
}

#[derive(Clone, Default)]
pub(super) struct Sought {
    tries: Rc<Cell<u8>>,
    card: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Sought {
    pub(super) fn begins(&self) {
        self.tries.set(MOST_TRIES);
    }

    fn is_on(&self) -> bool {
        self.tries.get() > 0
    }

    fn has_tried(&self, is_in_place: bool, is_opening: bool) {
        self.tries.set(match (is_opening, is_in_place) {
            (true, _) => self.tries.get(),
            (false, true) => 0,
            (false, false) => self.tries.get().saturating_sub(1),
        });
    }
}

impl SessionView {
    fn brings_the_form_into_sight(&mut self, key: EventId, cx: &mut Context<Self>) {
        let is_opening = self.folds.moves(self.fold_of_a_rule(key), cx);
        let sought = self.rules.form_of(key).map(|form| form.sought.clone());
        let Some((sought, card)) = sought.and_then(|it| Some((it.clone(), it.card.take()?))) else {
            return;
        };
        let by = way_into(self.list.viewport_bounds(), card);
        sought.has_tried(by == Pixels::ZERO, is_opening);
        if by != Pixels::ZERO {
            self.goes_elsewhere();
            self.steady.rolls(&self.list, by);
            cx.notify();
        }
    }
}

pub(super) fn sought(
    view: &SessionView,
    key: EventId,
    cx: &Context<SessionView>,
) -> Option<impl IntoElement + use<>> {
    let form = view.rules.form_of(key)?;
    if !form.sought.is_on() {
        return None;
    }
    let (entity, place) = (cx.entity(), Rc::clone(&form.sought.card));
    let mark = canvas(
        move |card, window, cx| {
            place.set(Some(card));
            window.defer(cx, move |_, cx| {
                entity.update(cx, |view, cx| view.brings_the_form_into_sight(key, cx));
            });
        },
        |_, (), _, _| {},
    );
    Some(mark.absolute().inset_0())
}

pub(super) fn rests_on_whole_lines(text: &Entity<TextareaState>, cx: &mut App) {
    let state = text.read(cx);
    let Some(line) = state.line_height().map(|line| f64::from(f32::from(line))) else {
        return;
    };
    let at = state.scroll_y_f64();
    let whole = (at / line).round() * line;
    if (at - whole).abs() < 0.5 {
        return;
    }
    let text = text.downgrade();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(motion::FAST).await;
        text.update(cx, |text, cx| {
            if (text.scroll_y_f64() - at).abs() < f64::EPSILON {
                text.set_scroll_y_f64(whole, cx);
            }
        })
        .ok();
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px, size};

    use super::*;

    fn between(top: f32, bottom: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(top)), size(px(100.), px(bottom - top)))
    }

    #[test]
    fn a_card_comes_whole_and_one_too_tall_shows_its_beginning() {
        let sight = between(50., 450.);
        assert_eq!(way_into(sight, between(100., 300.)), px(0.));
        assert_eq!(way_into(sight, between(-60., 200.)), px(122.));
        assert_eq!(way_into(sight, between(300., 500.)), px(-62.));
        assert_eq!(way_into(sight, between(100., 900.)), px(-38.));
        assert_eq!(way_into(sight, between(62., 900.)), px(0.));
    }
}
