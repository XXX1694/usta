use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, HighlightStyle, Pixels, SharedString, StyledText, Window, div};

use super::ask::Ask;
use super::leaf::Leaf;
use super::turn::{turned, words};
use crate::cockpit::{Cockpit, HomeKey};
use crate::tokens::{Type, home, mix, size, space};
use crate::words::Words as _;
use crate::{ids, new_session};

const NUMBERS: [&str; 11] = [
    "No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
];

fn spelled(count: usize) -> String {
    NUMBERS
        .get(count)
        .map_or_else(|| count.to_string(), |word| (*word).to_owned())
}

fn first_sentence(needing: usize) -> String {
    match needing {
        0 => "Nothing needs you.".to_owned(),
        1 => "One needs you.".to_owned(),
        many => format!("{} need you.", spelled(many)),
    }
}

fn second_sentence(working: usize, ready: usize) -> String {
    let told = [(working, "working"), (ready, "ready")];
    let mut parts = told
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, what)| format!("{} {what}", spelled(count)));
    match (parts.next(), parts.next()) {
        (Some(first), Some(rest)) => format!(" {first}, {}.", rest.to_lowercase()),
        (Some(only), None) => format!(" {only}."),
        _ => String::new(),
    }
}

fn told(cockpit: &Entity<Cockpit>, cx: &App) -> Sentence {
    let state = cockpit.read(cx).state();
    let within = |key: HomeKey| {
        state
            .active_sessions()
            .filter(|session| HomeKey::of(session) == key)
            .count()
    };
    let first = first_sentence(state.needs_you_count());
    let second = second_sentence(within(HomeKey::Working), within(HomeKey::Review));
    (first, second)
}

type Sentence = (String, String);

pub(super) fn grows(leaf: Leaf) -> Pixels {
    let large = match leaf {
        Leaf::Annotated => size::DISPLAY_LINE,
        Leaf::Plain => home::NARROW_SENTENCE,
    };
    (large - size::HEADLINE).px()
}

fn kept(
    cockpit: &Entity<Cockpit>,
    stands_still: bool,
    window: &mut Window,
    cx: &mut App,
) -> Sentence {
    let fresh = told(cockpit, cx);
    let first = fresh.clone();
    let last = window.use_keyed_state(ids::HOME_SENTENCE, cx, move |_, _| first);
    if !stands_still {
        last.update(cx, |last, _| last.clone_from(&fresh));
    }
    last.read(cx).clone()
}

pub(super) fn headline(
    cockpit: &Entity<Cockpit>,
    leaf: Leaf,
    asks: &Ask,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let (first, second) = kept(cockpit, asks.stands_still(), window, cx);
    let steps_back = asks.session().is_some();
    let since = turned(ids::HOME_HEADLINE, &(first.clone(), steps_back), window, cx);
    let whole = words(since, window, cx);
    let after = turned(ids::HOME_HEADLINE_REST, &second, window, cx);
    let rest = words(after, window, cx).min(whole);
    let theme = cx.theme();
    let quiet = HighlightStyle {
        color: Some(mix(theme.background, theme.muted_foreground, rest)),
        ..HighlightStyle::default()
    };
    let bright = HighlightStyle {
        color: Some(mix(theme.background, theme.foreground, whole)),
        ..HighlightStyle::default()
    };
    let from = first.len();
    let sentence = SharedString::from(first + &second);
    let end = sentence.len();
    let drawn =
        StyledText::new(sentence.clone()).with_highlights([(0..from, bright), (from..end, quiet)]);
    div()
        .w_full()
        .relative()
        .top(space::S1 * (1.0 - whole))
        .map(|line| match (steps_back, leaf) {
            (true, _) => line.type_title().font_medium(),
            (false, Leaf::Annotated) => line.type_display(),
            (false, Leaf::Plain) => line.type_heading(),
        })
        .child(drawn.test_text(sentence))
}

pub(super) fn begin(cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let launcher = cockpit.clone();
    Button::new(ids::HOME_NEW_SESSION)
        .label("New session")
        .commit(false, cx)
        .on_click(move |_, window, cx| {
            new_session::open(&launcher, None, window, cx);
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sentence_answers_whether_anything_needs_the_person() {
        assert_eq!(first_sentence(0), "Nothing needs you.");
        assert_eq!(first_sentence(1), "One needs you.");
        assert_eq!(first_sentence(2), "Two need you.");
        assert_eq!(first_sentence(12), "12 need you.");
    }

    #[test]
    fn the_second_sentence_says_what_goes_on_without_the_person() {
        assert_eq!(second_sentence(3, 1), " Three working, one ready.");
        assert_eq!(second_sentence(3, 0), " Three working.");
        assert_eq!(second_sentence(0, 2), " Two ready.");
        assert_eq!(second_sentence(0, 0), "");
    }
}
