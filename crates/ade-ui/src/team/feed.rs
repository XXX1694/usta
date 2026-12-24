use ade_core::{EventId, Party, Picture, Standing, Word, WordKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, HighlightStyle, Hsla, SharedString, Stateful, StyledText,
    TestSupportExt, Window, div, relative,
};

use super::around::Around;
use super::plan::Place;
use super::who::Cast;
use super::words::{NOT_DELIVERED, answered, is_said, parties, since, told};
use super::{Only, TeamView};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::format::counted;
use crate::ids;
use crate::tokens::{Type, motion, radius, space, team};
use crate::widgets::inline_icon;

const FAILED: &str = "failed";
const TO: &str = "to";
const SHOW_ALL: &str = "Show all";
const BETWEEN: &str = "between them";

pub(super) fn told_ink(word: &Word, cx: &App) -> Hsla {
    match word.kind {
        WordKind::Ask => fill::soft(cx),
        _ if word.is_lost() => cx.theme().danger,
        _ => cx.theme().foreground,
    }
}

pub(super) fn names(word: &Word, cast: &Cast, cx: &App) -> Div {
    let (from, to) = parties(word, cast);
    let trouble = match word.kind {
        WordKind::Fault => Some(FAILED),
        _ => word.is_lost().then_some(NOT_DELIVERED),
    };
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
                .child(SharedString::from(format!("{TO} {to}")))
        }))
        .children(trouble.map(|trouble| {
            div()
                .flex_none()
                .text_color(cx.theme().danger)
                .child(trouble)
        }))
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
        let said = picture.words.iter().filter(|word| is_said(word, picture));
        let said: Vec<&Word> = said.collect();
        let line = div().flex_none().w_full().h(team::NEWEST);
        let Some(last) = said.last().filter(|_| around.rewinds.is_none()) else {
            return Some(line.into_any_element());
        };
        let is_a_film = around.eye.is_a_film();
        let word = Some(last).filter(|word| is_a_film || !is_told_above(word, picture));
        let all = counted(said.len(), "message");
        let theme = cx.theme();
        let came = around.eye.share(last.id(), last.at, motion::WORDS_COME);
        let body = div().flex_1().min_w_0().truncate();
        let body = match word {
            Some(word) => {
                let (from, to) = parties(word, around.cast);
                let to = to.map(|to| format!(" {TO} {to}")).unwrap_or_default();
                let whose = format!("{from}{to}: ");
                let line = format!("{whose}{}", told(word, around.cast)).replace('\n', " ");
                let ink = HighlightStyle {
                    color: Some(fill::soft(cx)),
                    ..HighlightStyle::default()
                };
                let bright = [(whose.len()..line.len(), ink)];
                body.child(StyledText::new(line).with_highlights(bright))
            }
            None => body.child(SharedString::from(format!("{all} {BETWEEN}"))),
        };
        let more =
            (word.is_some() && said.len() > 1).then(|| match around.plan.width < team::TALK_WIDE {
                true => SharedString::from(said.len().to_string()),
                false => SharedString::from(format!("{} {BETWEEN}", said.len())),
            });
        let hover = fill::hover(cx);
        let id = last.id();
        let count_ink = match self.lit == Some(id) {
            true => fill::idle_lit(cx),
            false => fill::idle(cx),
        };
        let icon = |icon: IconName| {
            h_flex()
                .flex_none()
                .w(team::SLOT)
                .justify_center()
                .child(inline_icon(icon).text_color(fill::idle(cx)))
        };
        let row = self
            .framed(
                ids::TEAM_LAST,
                Place::Talk,
                format!("{SHOW_ALL} {all}"),
                window,
                cx,
            )
            .h(team::NEWEST)
            .justify_center()
            .px(space::S2)
            .hover(move |row| row.bg(hover))
            .on_hover(cx.listener(move |this, over: &bool, _, cx| this.light_up(id, *over, cx)))
            .on_click(cx.listener(|this, _, _, cx| this.turn_the_talk(cx)))
            .child(
                h_flex()
                    .w_full()
                    .gap(space::S2)
                    .type_body()
                    .text_color(theme.muted_foreground)
                    .child(icon(IconName::Mail))
                    .child(body.relative().top(space::S1 * (1.0 - came)).opacity(came))
                    .children(more.map(|more| {
                        div()
                            .flex_none()
                            .ml(space::S2)
                            .text_color(count_ink)
                            .child(more)
                    }))
                    .child(icon(IconName::ChevronRight)),
            );
        Some(row.test_support().into_any_element())
    }

    pub(super) fn light_up(&mut self, word: EventId, over: bool, cx: &mut Context<Self>) {
        let lit = match over {
            true => Some(word),
            false => self.lit.filter(|lit| *lit != word),
        };
        if self.lit != lit {
            self.lit = lit;
            cx.notify();
        }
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
