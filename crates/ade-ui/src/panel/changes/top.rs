use std::time::Duration;

use ade_core::Evidence;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, Pixels, SharedString, TestSupportExt, div};

use super::footer::quiet;
use super::passing::Passage;
use super::road::{Road, height as height_of_the_road, line};
use crate::evidence::sign;
use crate::ids;
use crate::motion::{risen, words_shown};
use crate::tokens::motion::{WORDS_COME, WORDS_WAIT};
use crate::tokens::{Type, drop_to_baseline, ease_out, face, road, size, space};
use crate::widgets::plain;

pub(super) struct Heading {
    pub(super) id: ElementId,
    pub(super) words: String,
    pub(super) told: String,
    pub(super) is_the_end: bool,
    pub(super) figures: Option<Div>,
}

fn come(passage: &Passage<'_, Road>, wait: Duration) -> f32 {
    passage.passed.map_or(1.0, |passed| {
        let since = passed.saturating_sub(wait);
        ease_out(since.as_secs_f32() / WORDS_COME.as_secs_f32())
    })
}

pub(super) fn heading_comes(passage: &Passage<'_, Road>) -> f32 {
    come(passage, Duration::ZERO)
}

pub(super) fn rest_comes(passage: &Passage<'_, Road>) -> f32 {
    passage.passed.map_or(1.0, |passed| {
        ease_out(words_shown(passed.saturating_sub(WORDS_WAIT)))
    })
}

pub(super) fn height_over_the_heading(road: Option<&Road>) -> Pixels {
    match road.filter(|road| road.is_a_line()) {
        Some(_) => road::TOP + height_of_the_road() + road::OVER_THE_HEADING,
        None => road::TOP,
    }
}

pub(super) fn heading(heading: Heading, passage: &Passage<'_, Road>, cx: &App) -> Div {
    let told = SharedString::from(heading.told);
    let words = div()
        .id(heading.id)
        .aria_label(told)
        .min_w_0()
        .flex_1()
        .when(heading.is_the_end, |words| words.type_display())
        .when(!heading.is_the_end, |words| words.type_heading())
        .text_color(cx.theme().foreground)
        .child(plain(heading.words.into()))
        .test_support();
    let drops = drop_to_baseline(face::META, face::HEADING);
    let row = h_flex()
        .w_full()
        .gap(space::S3)
        .child(words)
        .children(heading.figures.map(|figures| figures.relative().top(drops)));
    risen(row, heading_comes(passage))
}

pub(super) fn over_the_heading(
    road: Option<&Road>,
    passage: &Passage<'_, Road>,
    cx: &App,
) -> Option<Div> {
    let road = road.filter(|road| road.is_a_line())?;
    let line = line(road, passage, cx);
    Some(div().w_full().pb(road::OVER_THE_HEADING).child(line))
}

pub(super) fn parted(told: &str) -> (String, Option<String>) {
    match told.split_once(". ") {
        Some((first, rest)) => (first.to_owned(), Some(rest.to_owned())),
        None => (told.trim_end_matches('.').to_owned(), None),
    }
}

pub(super) fn height_of_the_proof(evidence: Option<&Evidence>) -> Pixels {
    let Some(evidence) = evidence else {
        return Pixels::ZERO;
    };
    let rest = match parted(&evidence.line).1 {
        Some(_) => size::META_LINE.px(),
        None => Pixels::ZERO,
    };
    space::S4 + size::TITLE_LINE + rest
}

pub(super) fn proof(evidence: Evidence, cx: &App) -> AnyElement {
    let (first, rest) = parted(&evidence.line);
    let whole = SharedString::from(evidence.line);
    let spoken = whole.clone();
    let line = h_flex()
        .id(ids::CHANGES_PROOF)
        .aria_label(spoken)
        .w_full()
        .items_start()
        .gap(space::S2)
        .tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx))
        .child(h_flex().h(size::TITLE_LINE).child(sign(evidence.tone, cx)))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().type_body().truncate().child(plain(first.into())))
                .children(rest.map(|rest| quiet(rest, cx).truncate())),
        )
        .test_support();
    div().w_full().pt(space::S4).child(line).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::parted;

    #[test]
    fn the_first_sentence_is_said_and_the_rest_explains_it() {
        let two = parted("Tests passed. Nothing changed since.");
        assert_eq!(two.0, "Tests passed");
        assert_eq!(two.1.as_deref(), Some("Nothing changed since."));
        assert_eq!(parted("Tests passed."), ("Tests passed".to_owned(), None));
    }
}
