use ade_core::{EventId, Party, Picture, Standing, Word, WordKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, SharedString, Stateful, TestSupportExt, Window, div,
    relative,
};

use super::around::Around;
use super::plan::{Place, Talk};
use super::who::Cast;
use super::words::{NOT_DELIVERED, answered, is_said, parties, since, told};
use super::{Only, TeamView};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::format::counted;
use crate::ids;
use crate::tokens::{Type, radius, space, team};
use crate::widgets::inline_icon;

const ARROW: &str = "→";
const SHOW_ALL: &str = "Show all";

pub(super) fn told_ink(word: &Word, cx: &App) -> Hsla {
    match word.kind {
        WordKind::Fault => cx.theme().danger,
        WordKind::Ask => fill::soft(cx),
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
                .flex_none()
                .max_w(relative(team::FROM_SHARE))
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

fn time_of(word: &Word, picture: &Picture, cx: &App) -> Div {
    div()
        .flex_none()
        .type_note()
        .text_color(fill::idle(cx))
        .child(SharedString::from(since(picture, word.at)))
}

fn whom(word: &Word) -> Option<EventId> {
    match (&word.from, &word.to) {
        (Party::Member(key), _) | (_, Party::Member(key)) => Some(*key),
        _ => None,
    }
}

fn is_told_above(word: &Word, picture: &Picture) -> bool {
    let is_failed_now = |key: &EventId| {
        let who = picture.member(*key);
        who.is_some_and(|member| member.standing() == Standing::Failed)
    };
    match (&word.kind, &word.from) {
        _ if picture.is_over() => true,
        (WordKind::Fault, Party::Member(key)) => is_failed_now(key),
        _ => false,
    }
}

fn said_shortly(word: &Word, is_a_line: bool, cast: &Cast, cx: &App) -> Div {
    let line = div()
        .min_w_0()
        .truncate()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(told(word, cast)));
    if !is_a_line {
        return v_flex().child(names(word, cast, cx)).child(line);
    }
    let (from, _) = parties(word, cast);
    let from = div()
        .flex_none()
        .max_w(relative(team::FROM_SHARE))
        .truncate()
        .type_meta()
        .text_color(fill::soft(cx))
        .child(SharedString::from(from));
    h_flex().gap(space::S2).child(from).child(line)
}

impl TeamView {
    fn said_row(&self, word: &Word, place: usize, cx: &Context<Self>) -> Stateful<Div> {
        let id = word.id();
        let ground = fill::hover(cx);
        let is_lit = self.lit == Some(id);
        h_flex()
            .id(ids::team_word(id, place))
            .flex_none()
            .w_full()
            .px(space::S2)
            .gap(space::S3)
            .rounded(radius::MD)
            .when(is_lit, |row| row.bg(ground))
            .hover(move |row| row.bg(ground))
            .on_hover(cx.listener(move |this, over: &bool, _, cx| this.light_up(id, *over, cx)))
            .when_some(whom(word), |row, key| {
                row.cursor_pointer().keyboard_stop(cx).on_click(
                    cx.listener(move |this, _, window, cx| this.enter(Some(key), window, cx)),
                )
            })
    }

    pub(super) fn word_row(
        &self,
        word: &Word,
        place: usize,
        (picture, cast): (&Picture, &Cast),
        cx: &Context<Self>,
    ) -> AnyElement {
        let answer = answered(word);
        self.said_row(word, place, cx)
            .h(team::WORD)
            .items_start()
            .pt(space::S0_5)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(names(word, cast, cx))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap(space::S2)
                            .type_body()
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(told_ink(word, cx))
                                    .child(SharedString::from(told(word, cast))),
                            )
                            .children(answer.map(|answer| {
                                div()
                                    .flex_none()
                                    .type_meta()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(answer)
                            })),
                    ),
            )
            .child(time_of(word, picture, cx))
            .test_support()
            .into_any_element()
    }

    pub(super) fn last_said(
        &self,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let picture = around.picture;
        let said: Vec<&Word> = picture
            .words
            .iter()
            .filter(|word| is_said(word, picture))
            .collect();
        let all = counted(said.len(), "message");
        let word = said.last().filter(|word| !is_told_above(word, picture));
        let ends = h_flex()
            .flex_none()
            .gap(space::S1)
            .children(word.map(|word| time_of(word, picture, cx)))
            .child(
                h_flex()
                    .size(team::SLOT)
                    .justify_center()
                    .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx))),
            );
        let is_a_line = around.plan.talk == Talk::InALine;
        let body = match word {
            Some(word) => said_shortly(word, is_a_line, around.cast, cx),
            None => div()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(all.clone())),
        };
        let label = format!("{SHOW_ALL} {all}");
        let id = said.last()?.id();
        let row = self
            .framed(ids::TEAM_LAST, Place::Talk, label, window, cx)
            .on_hover(cx.listener(move |this, over: &bool, _, cx| this.light_up(id, *over, cx)))
            .on_click(cx.listener(|this, _, _, cx| this.turn_the_talk(cx)))
            .pl(space::S2)
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(space::S3)
                    .child(body.flex_1().min_w_0())
                    .child(ends),
            );
        let row = match is_a_line {
            true => row.h(team::NEWEST).justify_center(),
            false => row.mt(space::S3).py(space::S1),
        };
        Some(row.test_support().into_any_element())
    }

    pub(super) fn feed(&self, around: &Around<'_>, cx: &Context<Self>) -> Div {
        let (picture, cast, only) = (around.picture, around.cast, self.only);
        let wanted = picture.words.iter().filter(|word| is_said(word, picture));
        let wanted = wanted.filter(|word| is_wanted(word, only));
        let rows: Vec<AnyElement> = wanted
            .enumerate()
            .map(|(place, word)| self.word_row(word, place, (picture, cast), cx))
            .collect();
        let spare = self.spare_room(rows.len());
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(self.feed_head(picture, cast, cx))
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
                                    .pb(space::S4 + spare)
                                    .gap(space::S1)
                                    .children(rows),
                            )
                            .test_support(),
                    )
                    .child(self.at_the_end()),
            )
    }
}
