use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Entity, HighlightStyle, Pixels, Role, SharedString, StyledText, TestSupportExt, Window,
    div,
};

use super::ask::Ask;
use super::leaf::{Columns, Leaf};
use super::stand::Stand;
use super::turn::{turned, words};
use crate::cockpit::Cockpit;
use crate::names::Script;
use crate::tokens::{Type, face, home, mix, size, space};
use crate::words::Words as _;
use crate::{ids, new_session};

type Sentence = (String, String);

pub(super) fn grows(leaf: Leaf) -> Pixels {
    let large = match leaf {
        Leaf::Annotated => size::DISPLAY_LINE,
        Leaf::Plain => home::NARROW_SENTENCE,
    };
    (large - size::HEADLINE).px()
}

fn kept(fresh: Sentence, stands_still: bool, window: &mut Window, cx: &mut App) -> Sentence {
    let first = fresh.clone();
    let last = window.use_keyed_state(ids::HOME_SENTENCE, cx, move |_, _| first);
    if !stands_still {
        last.update(cx, |last, _| last.clone_from(&fresh));
    }
    last.read(cx).clone()
}

pub(super) fn headline(
    stand: &Stand,
    columns: Columns,
    asks: &Ask,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let (leaf, steps_back) = (columns.leaf, asks.session().is_some());
    let script = match (steps_back, leaf) {
        (true, _) => Script::name(face::TITLE.px()),
        (false, Leaf::Annotated) => Script::title(face::DISPLAY.px()),
        (false, Leaf::Plain) => Script::title(face::HEADING.px()),
    };
    let fresh = stand.said(|whole| script.reaches(whole, window, cx) <= columns.text);
    let (first, second) = kept(fresh, asks.stands_still(), window, cx);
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
        .id(ids::HOME_HEADLINE)
        .role(Role::Heading)
        .aria_label(sentence.clone())
        .w_full()
        .relative()
        .top(space::S1 * (1.0 - whole))
        .map(|line| match (steps_back, leaf) {
            (true, _) => line.type_title().font_medium(),
            (false, Leaf::Annotated) => line.type_display(),
            (false, Leaf::Plain) => line.type_heading(),
        })
        .child(drawn.test_text(sentence))
        .test_support()
}

pub(super) fn begin(cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let launcher = cockpit.clone();
    Button::new(ids::HOME_NEW_SESSION)
        .label(say::commands::new_session())
        .commit(false, cx)
        .on_click(move |_, window, cx| {
            new_session::open(&launcher, None, window, cx);
        })
}
