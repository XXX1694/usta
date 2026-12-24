use std::sync::Arc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, IntoElement, SharedString, Window, div};

use crate::figures::figures;
use crate::motion::{now, progress};
use crate::tokens::motion::WORDS_COME;
use crate::tokens::{Type, space};

const A_DIGIT: char = '#';

#[derive(IntoElement)]
pub(super) struct Telling {
    id: ElementId,
    text: String,
}

pub(super) fn telling(id: impl Into<ElementId>, text: String) -> Telling {
    Telling {
        id: id.into(),
        text,
    }
}

fn words_of(text: &str) -> String {
    let runs = runs(text).into_iter();
    let words = runs.map(|(run, is_figure)| match is_figure {
        true => A_DIGIT.to_string(),
        false => run.to_owned(),
    });
    words.collect()
}

fn runs(text: &str) -> Vec<(&str, bool)> {
    let is_a_digit = |letter: char| letter.is_ascii_digit();
    let mut runs = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let is_figure = is_a_digit(first);
        let ends = rest.find(|letter: char| is_a_digit(letter) != is_figure);
        let (run, after) = rest.split_at(ends.unwrap_or(rest.len()));
        runs.push((run, is_figure));
        rest = after;
    }
    runs
}

struct Told {
    words: String,
    since: Option<Instant>,
}

impl RenderOnce for Telling {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, text } = self;
        let words = words_of(&text);
        let first = words.clone();
        let state = window.use_keyed_state(id.clone(), cx, |_, _| Told {
            words: first,
            since: None,
        });
        let at = now(cx);
        if state.read(cx).words != words {
            let words = words.clone();
            state.update(cx, |told, _| {
                *told = Told {
                    words,
                    since: Some(at),
                };
            });
        }
        let since = state.read(cx).since;
        let share = progress(true, since, WORDS_COME, window, cx);
        let own = ElementId::NamedChild(Arc::new(id), words.into());
        let runs = runs(&text).into_iter().enumerate();
        let parts = runs.map(|(place, (run, is_figure))| match is_figure {
            true => {
                let id = ElementId::NamedChild(Arc::new(own.clone()), place.to_string().into());
                figures(id, run.to_owned()).into_any_element()
            }
            false => {
                let run = run.replace(' ', "\u{a0}");
                let words = div().flex_none().child(SharedString::from(run));
                words.into_any_element()
            }
        });
        div()
            .relative()
            .top(space::S1 * (1.0 - share))
            .opacity(share)
            .flex()
            .flex_none()
            .whitespace_nowrap()
            .tabular()
            .children(parts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_are_told_apart_from_the_words_around_them() {
        let told = runs("All done in 2m 36s");
        assert_eq!(
            told,
            [
                ("All done in ", false),
                ("2", true),
                ("m ", false),
                ("36", true),
                ("s", false)
            ]
        );
        assert!(runs("").is_empty());
    }

    #[test]
    fn only_figures_changed_when_the_words_stay() {
        assert_eq!(words_of("9 at work"), words_of("10 at work"));
        assert_ne!(words_of("6 at work"), words_of("1 needs you"));
    }
}
