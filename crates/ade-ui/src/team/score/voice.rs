use ade_core::Standing;
use ade_core::team::Member;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, Hsla, Pixels, SharedString, TestSupportExt, Window,
    div, px,
};

use super::super::TeamView;
use super::super::around::Around;
use super::super::measure::width_of;
use super::super::plan::Row;
use super::super::rows::fold_words;
use super::super::who::mark;
use super::super::words;
use super::bars::Bar;
use super::words_at::{Now, words_at};
use crate::fill;
use crate::ids;
use crate::tokens::{Type, face, score, size, space, team};
use crate::widgets::{dot, inline_icon};

fn is_bright(member: &Member) -> bool {
    matches!(
        member.standing(),
        Standing::Starts | Standing::Works | Standing::AsksYou | Standing::Failed
    )
}

fn name_of(name: String, sign: AnyElement, ink: Hsla) -> Div {
    h_flex()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(score::NAME)
        .pr(space::S2)
        .child(h_flex().flex_none().w(score::NAME_AT).child(sign))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(ink)
                .child(SharedString::from(name)),
        )
}

impl TeamView {
    fn task_of(member: &Member, around: &Around<'_>) -> SharedString {
        let told = match (member.is_main(), member.task()) {
            (true, _) | (_, "") => words::now(member, around.cast),
            (false, task) => around.cast.near(task),
        };
        told.replace('\n', " ").into()
    }

    fn task_at_the_bar(
        &self,
        (whole, now): (&Member, Option<&Member>),
        (bar, is_lit): (&Bar, bool),
        around: &Around<'_>,
        window: &Window,
        cx: &App,
    ) -> Option<Div> {
        let lanes = around.lanes;
        let piece = bar.last_work()?;
        let told = Self::task_of(whole, around);
        let long = width_of(&told, face::META.px(), FontWeight::NORMAL, window, cx) + 1.0;
        let stands = match now {
            None => Now::ToCome,
            Some(_) if matches!(whole.standing(), Standing::Starts | Standing::Works) => Now::Works,
            Some(_) => Now::Rests,
        };
        let ends = (lanes.at(piece.from), lanes.at(piece.to));
        let at = words_at(long, ends, lanes, stands)?;
        let theme = cx.theme();
        let ink = match now {
            None => fill::off(cx),
            Some(now) if is_lit || is_bright(now) => theme.foreground,
            Some(now) if now.is_open() => fill::soft(cx),
            Some(_) => theme.muted_foreground,
        };
        let words = div()
            .w(px(at.wide))
            .truncate()
            .type_meta()
            .text_color(ink)
            .child(told);
        let air = match at.is_in_the_bar {
            true => 0.0,
            false => team::AIR,
        };
        let words = div()
            .px(px(air))
            .when(air > 0.0, |words| words.bg(theme.background))
            .child(words);
        let words = h_flex()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(at.left - air))
            .child(words);
        Some(words)
    }

    fn waits_at(&self, member: &Member, bar: &Bar, around: &Around<'_>, cx: &App) -> Option<Div> {
        let asks = bar.asks()?;
        let side: Pixels = size::DOT;
        let sign = dot(fill::waiting(cx))
            .id(ids::team_asks(member.key()))
            .absolute()
            .left(px(around.lanes.at(asks.from) + score::STEM_AIR))
            .top((score::ROW.px() - side) / 2.)
            .test_support();
        Some(div().absolute().inset_0().child(sign))
    }

    pub(super) fn voice(
        &self,
        row: &Row<'_>,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let place = row.place();
        let theme = cx.theme();
        let Row::Member { member: whole, .. } = row else {
            let sign = inline_icon(IconName::ChevronRight).text_color(fill::idle(cx));
            let words = fold_words(row);
            let name = name_of(
                words.clone(),
                sign.into_any_element(),
                theme.muted_foreground,
            );
            return self
                .framed(ids::team_fold(place), place, words)
                .h(score::ROW)
                .child(name)
                .on_click(cx.listener(move |this, _, _, cx| this.open_fold(place, cx)))
                .test_support()
                .map(|row| self.stop(place, row, window, cx))
                .into_any_element();
        };
        let key = whole.key();
        let now = around.picture.who(key);
        let came = now.map(|now| around.eye.came(now));
        let (opened, words) = came.map_or((1.0, 1.0), |came| (came.opened, came.words));
        let is_lit = self.plate.is_over(place) || self.lit_for(key, around) > 0.0;
        let name = around.cast.name(key);
        let ink = match now {
            None => fill::off(cx),
            Some(now) if is_lit || is_bright(now) => theme.foreground,
            Some(_) => theme.muted_foreground,
        };
        let spoken = now.map_or_else(
            || say::team::not_called_yet().to_owned(),
            |now| words::spoken(now, around.cast),
        );
        let bar = Bar::of(whole, around.scale, around.whole.at);
        let asks = now.and_then(|now| {
            let bar = Bar::of(now, around.scale, around.eye.at);
            self.waits_at(now, &bar, around, cx)
        });
        let sign = mark(now.unwrap_or(whole), size::ICON.px(), cx);
        let line = div()
            .absolute()
            .inset_0()
            .opacity(words)
            .child(name_of(name.clone(), sign, ink))
            .children(self.task_at_the_bar((whole, now), (&bar, is_lit), around, window, cx))
            .children(asks);
        self.framed(ids::team_member(key), place, format!("{name}, {spoken}"))
            .h(px(score::ROW.points() * opened))
            .when(opened < 1.0, |row| row.overflow_hidden())
            .child(line)
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                this.go_over(place, *over, cx);
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.press_member(key, window, cx);
            }))
            .test_support()
            .map(|row| self.stop(place, row, window, cx))
            .into_any_element()
    }
}
