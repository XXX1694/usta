use gpui_kit::{App, IntoElement, SharedString, Window};

use super::{Choice, Other, Weight, open};

pub struct Doubt {
    pub title: SharedString,
    pub answer: &'static str,
    pub safe: Option<&'static str>,
}

pub fn weigh<B: IntoElement + 'static>(
    doubt: Doubt,
    body: impl Fn(&App) -> B + 'static,
    window: &mut Window,
    cx: &mut App,
    answered: impl Fn(&mut Window, &mut App) + 'static,
    taken: impl Fn(&mut Window, &mut App) + 'static,
) {
    let mut choice = Choice::new(doubt.answer, Weight::Usual, answered, cx);
    choice.other = doubt
        .safe
        .map(|label| Other::new(label, Weight::Usual, taken, cx));
    let other = choice.other.as_ref().map(|other| other.focus.clone());
    let safe = other.unwrap_or_else(|| choice.no.clone());
    open(doubt.title, body, choice, window, cx);
    safe.focus(window, cx);
}
