use std::time::Instant;

use gpui_kit::{App, Global};

use crate::motion::now;
use crate::tokens::waits::HANDS_ARE_STILL;

struct Left(Instant);

impl Global for Left {}

pub(crate) fn the_keyboard_lost_its_place(cx: &mut App) {
    let at = now(cx);
    cx.set_global(Left(at));
}

pub(crate) fn is_typed_for_what_left(cx: &App) -> bool {
    let since = cx.try_global::<Left>().map(|left| left.0);
    since.is_some_and(|since| now(cx).saturating_duration_since(since) < HANDS_ARE_STILL)
}

pub(crate) fn the_hands_go_on(cx: &mut App) {
    if is_typed_for_what_left(cx) {
        the_keyboard_lost_its_place(cx);
    }
}
