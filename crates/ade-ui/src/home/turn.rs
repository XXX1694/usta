use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Window, div};

use crate::motion::{now, progress, risen};
use crate::tokens::motion::WORDS_COME;

struct Said<T> {
    value: T,
    since: Option<Instant>,
}

pub(super) fn turned<T: PartialEq + Clone + 'static>(
    id: impl Into<ElementId>,
    value: &T,
    window: &mut Window,
    cx: &mut App,
) -> Option<Instant> {
    let first = value.clone();
    let said = window.use_keyed_state(id, cx, move |_, _| Said {
        value: first,
        since: None,
    });
    let at = now(cx);
    said.update(cx, |said, _| {
        if said.value != *value {
            said.value = value.clone();
            said.since = Some(at);
        }
        said.since
    })
}

pub(super) fn words(since: Option<Instant>, window: &Window, cx: &App) -> f32 {
    progress(true, since, WORDS_COME, window, cx)
}

pub(super) fn coming(shown: f32) -> Div {
    let body = div().w_full();
    match shown < 1.0 {
        true => risen(body, shown),
        false => body.relative(),
    }
}
