use ade_core::team::Member;
use ade_core::{Party, Picture, Word, WordKind};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Hsla, SharedString, TestSupportExt, div};

use super::eye::Eye;
use super::who::{Cast, mark, slot};
use super::words::{NOT_DELIVERED, parties, since, told};
use super::{Only, TeamView};
use crate::fill;
use crate::ids;
use crate::tokens::{Type, radius, size, space, team};
use crate::widgets::ROW_GROUP;

const ARROW: &str = "→";
const TALK: &str = "Messages";

fn author<'a>(word: &Word, picture: &'a Picture) -> Option<&'a Member> {
    match &word.from {
        Party::Member(key) => picture.member(*key),
        Party::Main => Some(&picture.main),
        Party::You | Party::Stranger(_) => None,
    }
}

pub(super) fn told_ink(word: &Word, cx: &App) -> Hsla {
    match word.kind {
        WordKind::Fault => cx.theme().danger,
        WordKind::Ask => fill::waiting(cx),
        _ if word.is_lost() => cx.theme().danger,
        _ => cx.theme().foreground,
    }
}

pub(super) fn names(word: &Word, cast: &Cast, cx: &App) -> Div {
    let (from, to) = parties(word, cast);
    h_flex()
        .min_w_0()
        .gap(space::S1)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(fill::soft(cx))
                .child(SharedString::from(from)),
        )
        .children(to.map(|to| {
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(format!("{ARROW} {to}")))
        }))
        .when(word.is_lost(), |names| {
            names.child(
                div()
                    .flex_none()
                    .text_color(cx.theme().danger)
                    .child(NOT_DELIVERED),
            )
        })
}

pub(super) fn is_wanted(word: &Word, only: Only) -> bool {
    match only {
        Only::Everyone => true,
        Only::One(key) => word.is_by_or_to(key),
    }
}

impl TeamView {
    pub(super) fn word_row(
        &self,
        word: &Word,
        place: usize,
        (picture, cast): (&Picture, &Cast),
        eye: &Eye<'_>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let shown = eye.share(word.id(), word.at, team::ARRIVES);
        let is_alone = picture.members.len() < 2;
        let sign = author(word, picture).map(|member| mark(member, is_alone, size::META_LINE, cx));
        let to = match (&word.from, &word.to) {
            (Party::Member(key), _) | (_, Party::Member(key)) => Some(*key),
            _ => None,
        };
        let hover = fill::hover(cx);
        h_flex()
            .id(ids::team_word(word.id(), place))
            .group(ROW_GROUP)
            .w_full()
            .h(team::WORD)
            .items_start()
            .pt(space::S0_5)
            .px(space::S2)
            .gap(space::S2)
            .rounded(radius::MD)
            .opacity(shown)
            .hover(move |row| row.bg(hover))
            .child(
                div()
                    .flex_none()
                    .w(team::TIME)
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(SharedString::from(since(picture, word.at))),
            )
            .child(match sign {
                Some(sign) => sign,
                None => slot(div()),
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(names(word, cast, cx))
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .truncate()
                            .type_body()
                            .text_color(told_ink(word, cx))
                            .child(SharedString::from(told(word))),
                    ),
            )
            .when_some(to, |row, key| {
                row.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_member(Some(key), cx)))
            })
            .test_support()
            .into_any_element()
    }

    pub(super) fn feed(
        &self,
        picture: &Picture,
        cast: &Cast,
        eye: &Eye<'_>,
        cx: &Context<Self>,
    ) -> Div {
        let only = self.only;
        let wanted = picture.words.iter().filter(|word| is_wanted(word, only));
        let rows: Vec<AnyElement> = wanted
            .enumerate()
            .map(|(place, word)| self.word_row(word, place, (picture, cast), eye, cx))
            .collect();
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(self.feed_head(TALK, picture, cast, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        div()
                            .id(ids::TEAM_FEED)
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.feed)
                            .child(
                                v_flex()
                                    .flex_none()
                                    .w_full()
                                    .pb(space::S4 + self.spare_room(rows.len()))
                                    .gap(space::S1)
                                    .children(rows),
                            ),
                    )
                    .child(self.at_the_end()),
            )
    }
}
