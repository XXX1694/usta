use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, IntoElement, Pixels, SharedString, Window, div};

use crate::motion::{now, progress};
use crate::tokens::{Type, space, team};

struct Shown {
    text: SharedString,
    before: Option<SharedString>,
    since: Option<Instant>,
}

#[derive(IntoElement)]
pub(super) struct Rolling {
    id: ElementId,
    text: SharedString,
    line: Pixels,
}

#[derive(Debug, PartialEq, Eq)]
enum Part {
    Words(String),
    Stands(char),
    Rolls { from: char, to: char },
}

impl Rolling {
    pub(super) fn new(id: impl Into<ElementId>, text: String, line: Pixels) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            line,
        }
    }
}

fn parts(before: Option<&str>, text: &str) -> Option<Vec<Part>> {
    let before: Vec<char> = before.unwrap_or(text).chars().collect();
    if before.len() != text.chars().count() {
        return None;
    }
    let mut parts: Vec<Part> = Vec::new();
    for (from, to) in before.into_iter().zip(text.chars()) {
        let (was_digit, is_digit) = (from.is_ascii_digit(), to.is_ascii_digit());
        if was_digit != is_digit || (!is_digit && from != to) {
            return None;
        }
        match parts.last_mut() {
            Some(Part::Words(words)) if !is_digit => words.push(to),
            _ if !is_digit => parts.push(Part::Words(to.to_string())),
            _ if from == to => parts.push(Part::Stands(to)),
            _ => parts.push(Part::Rolls { from, to }),
        }
    }
    Some(parts)
}

fn wheel(from: char, to: char, share: f32, line: Pixels) -> Div {
    let digit = |digit: char| div().child(SharedString::from(digit.to_string()));
    div()
        .relative()
        .flex_none()
        .h(line)
        .overflow_hidden()
        .child(digit(to).relative().top(line * (1.0 - share)))
        .child(digit(from).absolute().left_0().top(line * -share))
}

impl RenderOnce for Rolling {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, text, line } = self;
        let first = text.clone();
        let state = window.use_keyed_state(id, cx, |_, _| Shown {
            text: first,
            before: None,
            since: None,
        });
        let at = now(cx);
        if state.read(cx).text != text {
            let told = text.clone();
            state.update(cx, |shown, _| {
                shown.before = Some(std::mem::replace(&mut shown.text, told));
                shown.since = Some(at);
            });
        }
        let shown = state.read(cx);
        let (before, since) = (shown.before.clone(), shown.since);
        let share = progress(true, since, team::DIGIT, window, cx);
        let row = div().flex().flex_none().whitespace_nowrap().tabular();
        let before = before.filter(|_| share < 1.0);
        let Some(parts) = parts(before.as_deref(), &text) else {
            let rise = space::S1 * (1.0 - share);
            return row.child(div().relative().top(rise).opacity(share).child(text));
        };
        row.children(parts.into_iter().map(|part| {
            match part {
                Part::Words(words) => {
                    let words = words.replace(' ', "\u{a0}");
                    div().flex_none().child(SharedString::from(words))
                }
                Part::Stands(digit) => div()
                    .flex_none()
                    .child(SharedString::from(digit.to_string())),
                Part::Rolls { from, to } => wheel(from, to, share, line),
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_digit_that_changed_rolls() {
        let told = parts(Some("All done in 2m 35s"), "All done in 2m 36s").unwrap();
        let rolls = |part: &&Part| matches!(part, Part::Rolls { .. });
        assert_eq!(told.iter().filter(rolls).count(), 1);
        assert!(told.contains(&Part::Rolls { from: '5', to: '6' }));
        assert!(told.contains(&Part::Stands('3')));
    }

    #[test]
    fn other_words_do_not_roll() {
        assert_eq!(parts(Some("6 at work"), "1 needs you"), None);
        assert_eq!(parts(Some("9 at work"), "10 at work"), None);
        let first = parts(None, "6 at work").unwrap();
        assert_eq!(
            first,
            [Part::Stands('6'), Part::Words(" at work".to_owned())]
        );
    }
}
