use ade_core::Picture;
use ade_core::team::Member;
use ade_words as say;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Role as Aria, SharedString, TestSupportExt, Window, div};

use super::super::TeamView;
use super::super::around::Around;
use super::super::head::who_concludes;
use super::super::measure::as_many_as_fit;
use super::super::plan::{Key, Room};
use super::super::telling::telling;
use super::super::words::headline;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::session::first_words;
use crate::tokens::{Type, face, radius, score, size, space};

const ENDS: &str = ".";
const A_BOLD_WORD: f32 = 0.94;

fn ended(words: String) -> String {
    match words.is_empty() || words.ends_with(ENDS) {
        true => words,
        false => words + ENDS,
    }
}

impl TeamView {
    pub(super) fn sentence(
        &self,
        around: &Around<'_>,
        room: Room,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_wide = room.width >= score::LEAST.points();
        let size = match is_wide {
            true => face::DISPLAY,
            false => face::HEADING,
        };
        let told = headline(around.picture);
        let rest = told.rest.iter().map(|(_, told)| told);
        let whole = std::iter::once(&told.first).chain(rest);
        let whole = whole.cloned().collect::<Vec<_>>().join(", ");
        let first = ended(told.first);
        let bold = gpui_kit::FontWeight::SEMIBOLD;
        let taken = super::super::measure::width_of(&first, size.px(), bold, window, cx);
        let left = around.plan.width - taken - size.points();
        let rest = as_many_as_fit(&told.rest, left * A_BOLD_WORD, (size.px(), window, cx));
        let hint = self.whole_price(around.picture, cx);
        h_flex()
            .id(ids::TEAM_FIGURES)
            .flex_none()
            .w_full()
            .gap(space::S2)
            .overflow_hidden()
            .map(|line| match is_wide {
                true => line.type_display(),
                false => line.type_heading(),
            })
            .child(telling(ids::TEAM_HEADLINE, first))
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(telling(ids::TEAM_REST, ended(rest))),
            )
            .role(Aria::Heading)
            .aria_label(whole)
            .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            .test_support()
    }

    fn wants_a_word(&self, around: &Around<'_>, live: &Picture) -> Option<(Key, String, bool)> {
        let picture = around.picture;
        let everyone = || std::iter::once(&picture.main).chain(&picture.members);
        let told = |member: &Member| {
            let urgent = around.urgent(member)?;
            let is_beside = urgent.is_asked && around.is_asked_beside(member);
            let name = around.cast.name(member.key());
            let words = say::team::said_by(name, urgent.whole());
            (!is_beside).then_some((member.key(), words, urgent.is_asked))
        };
        let all: Vec<_> = everyone().filter_map(told).collect();
        let first = all
            .iter()
            .find(|(_, _, is_asked)| *is_asked)
            .or(all.first());
        if let Some((key, words, _)) = first {
            return Some((*key, words.clone(), true));
        }
        let key = who_concludes(live).filter(|_| picture.is_over())?;
        let member = live.who(key)?;
        let said = match key {
            None => first_words(member.said()?),
            Some(_) => first_words(member.report()?.1),
        };
        Some((key, around.cast.near(&said), false))
    }

    pub(super) fn what_is_told(
        &self,
        around: &Around<'_>,
        live: &Picture,
        cx: &Context<Self>,
    ) -> Div {
        let line = h_flex()
            .flex_none()
            .w_full()
            .h(score::TOLD)
            .items_start()
            .pt(score::OVER_THE_TOLD);
        let Some((key, words, is_bright)) = self.wants_a_word(around, live) else {
            return line;
        };
        let theme = cx.theme();
        let words = SharedString::from(words.replace('\n', " "));
        let told = div()
            .id(ids::TEAM_FOUND)
            .max_w_full()
            .h(size::BODY_LINE)
            .truncate()
            .rounded(radius::MD)
            .type_body()
            .text_color(match is_bright {
                true => theme.foreground,
                false => theme.muted_foreground,
            })
            .cursor_pointer()
            .role(Aria::Button)
            .aria_label(words.clone())
            .keyboard_stop(cx)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.press_member(key, window, cx);
            }))
            .child(words)
            .test_support();
        line.child(told)
    }
}
