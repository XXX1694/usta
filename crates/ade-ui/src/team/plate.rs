use std::time::Instant;

use ade_core::team::Member;
use ade_core::timeline::file_name;
use ade_core::{Picture, Word, WordKind};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Bounds, Context, Div, Hsla, Pixels, SharedString, Task,
    TestSupportExt, Window, anchored, deferred, div, point, px,
};

use super::TeamView;
use super::around::Around;
use super::plan::{Key, Place, text_left};
use super::words::{self, is_said, parties, told};
use crate::fill;
use crate::ids;
use crate::motion::now;
use crate::tokens::{Type, radius, size, space, team};
use crate::widgets::inline_icon;

#[derive(Default)]
pub(super) struct Plate {
    over: Option<Place>,
    of: Option<Key>,
    came: Option<Instant>,
    leaves: Option<Instant>,
    rests: Option<Task<()>>,
}

enum Side {
    OverTheChat,
    Under(Bounds<Pixels>),
    AtTheBar(Bounds<Pixels>, Pixels),
}

impl Plate {
    pub(super) fn is_over(&self, place: Place) -> bool {
        self.over == Some(place)
    }

    fn is_open(&self, at: Instant) -> bool {
        let goes = |since: Instant| at.saturating_duration_since(since) < team::PLATE_GOES;
        self.of.is_some() && self.leaves.is_none_or(goes)
    }

    fn shown(&self, window: &Window, cx: &App) -> Option<(Key, f32)> {
        let at = now(cx);
        let key = self.of.filter(|_| self.is_open(at))?;
        if cx.reduce_motion() {
            return self.leaves.is_none().then_some((key, 1.0));
        }
        let passed = |since: Option<Instant>| {
            let since = since.unwrap_or(at);
            at.saturating_duration_since(since).as_secs_f32()
        };
        let came = (passed(self.came) / team::PLATE_COMES.as_secs_f32()).min(1.0);
        let gone = passed(self.leaves) / team::PLATE_GOES.as_secs_f32();
        if came < 1.0 || self.leaves.is_some() {
            window.request_animation_frame();
        }
        Some((key, came * (1.0 - gone)))
    }
}

fn line(icon: IconName, text: String, ink: Hsla, cx: &App) -> Div {
    let line = h_flex()
        .flex_none()
        .h(size::META_LINE)
        .child(inline_icon(icon).text_color(fill::idle(cx)));
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .text_color(ink)
        .child(line)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_ellipsis()
                .line_clamp(team::PLATE_LINES)
                .child(SharedString::from(text)),
        )
}

fn files(member: &Member, around: &Around<'_>) -> Option<String> {
    let all: Vec<&str> = around
        .picture
        .files_of(member.key())
        .map(|file| file_name(&file.path))
        .collect();
    let told = all.len().min(team::PLATE_FILES);
    let first = all[..told].join(", ");
    match all.len() - told {
        _ if all.is_empty() => None,
        0 => Some(first),
        more => Some(say::roles::and_more(first, more)),
    }
}

fn last_message(member: &Member, around: &Around<'_>) -> Option<String> {
    let is_one = |word: &&Word| {
        let is_talk = word.kind == WordKind::Message && is_said(word, around.picture);
        is_talk && word.is_by_or_to(member.key())
    };
    let word = around.picture.words.iter().rev().find(is_one)?;
    let (from, to) = parties(word, around.cast);
    let whose = match to {
        Some(to) => say::team::from_to(from, to),
        None => from,
    };
    Some(format!("{whose}: {}", told(word, around.cast)))
}

fn now_icon(member: &Member) -> IconName {
    use ade_core::Standing::{AsksYou, Done, Failed, Left, Starts, Stopped, Waits, Works};
    match member.standing() {
        Starts | Works => IconName::Play,
        AsksYou => IconName::Hand,
        Waits => IconName::CircleDashed,
        Done => IconName::Check,
        Failed => IconName::X,
        Stopped | Left => IconName::Minus,
    }
}

fn time_of(member: &Member, around: &Around<'_>, cx: &App) -> Option<Div> {
    if member.is_main() {
        return None;
    }
    let key = member.key();
    let spent = words::span(member.worked(around.eye.at));
    let runs = words::runs(member).map(|runs| {
        div()
            .id(ids::team_runs(key))
            .aria_label(runs.clone())
            .child(SharedString::from(runs))
            .test_support()
    });
    let spent = div()
        .id(ids::team_spent(key))
        .aria_label(spent.clone())
        .child(SharedString::from(spent))
        .test_support();
    let time = h_flex().flex_none().gap(space::S2).tabular();
    Some(time.text_color(fill::idle(cx)).children(runs).child(spent))
}

fn body(member: &Member, around: &Around<'_>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let (soft, quiet) = (fill::soft(cx), theme.muted_foreground);
    let key = member.key();
    let urgent = around.urgent(member);
    let is_told_in_the_row = urgent.is_some() && !around.is_a_score;
    let act = urgent.as_ref().map(words::Urgent::whole);
    let act = act.unwrap_or_else(|| words::now(member, around.cast));
    let act = (!is_told_in_the_row).then(|| line(now_icon(member), act, soft, cx));
    let next = urgent.and_then(|urgent| urgent.next);
    let task = Some(member.task()).filter(|task| !task.is_empty());
    let head = h_flex()
        .w_full()
        .items_start()
        .gap(space::S3)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_medium()
                .text_color(theme.foreground)
                .child(SharedString::from(around.cast.name(key))),
        )
        .children(time_of(member, around, cx));
    v_flex()
        .id(ids::TEAM_PLATE)
        .w(team::PLATE)
        .p(space::S3)
        .gap(space::S2)
        .rounded(radius::LG)
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .type_meta()
        .child(v_flex().w_full().child(head).children(task.map(|task| {
            div()
                .w_full()
                .text_color(quiet)
                .child(SharedString::from(around.cast.near(task)))
        })))
        .children(act)
        .children(next.map(|next| {
            div()
                .w_full()
                .pl(size::ICON_SM + space::S2)
                .text_color(quiet)
                .child(SharedString::from(next))
        }))
        .children(last_message(member, around).map(|said| line(IconName::Mail, said, quiet, cx)))
        .children(files(member, around).map(|files| line(IconName::Files, files, quiet, cx)))
        .test_support()
        .into_any_element()
}

impl TeamView {
    pub(super) fn go_over(&mut self, place: Place, is_over: bool, cx: &mut Context<Self>) {
        if self.plate.is_over(place) == is_over {
            return;
        }
        let at = now(cx);
        self.plate.rests = None;
        if !is_over {
            self.plate.over = None;
            self.plate.leaves = self.plate.leaves.or(Some(at));
            cx.notify();
            return;
        }
        self.plate.over = Some(place);
        match place {
            Place::Member(key) if self.plate.is_open(at) => {
                self.plate.of = Some(key);
                self.plate.leaves = None;
            }
            Place::Member(key) => self.plate.rests = Some(Self::wait_for_the_plate(key, cx)),
            _ => self.plate.leaves = self.plate.leaves.or(Some(at)),
        }
        cx.notify();
    }

    fn wait_for_the_plate(key: Key, cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(team::PLATE_RESTS).await;
            let _ = this.update(cx, |this, cx| {
                this.plate.of = Some(key);
                this.plate.came = Some(now(cx));
                this.plate.leaves = None;
                cx.notify();
            });
        })
    }

    pub(super) fn put_the_plate_away(&mut self) {
        self.plate.of = None;
        self.plate.rests = None;
    }

    fn is_a_card_in_the_chat(&self, picture: &Picture, cx: &App) -> bool {
        let everyone = picture.members.iter().chain([&picture.main]);
        let asked = everyone.flat_map(|member| member.asks()).map(|ask| ask.id);
        let state = self.cockpit.read(cx).state();
        let told = self.shown.and_then(|shown| state.timeline(shown));
        let last = told.and_then(|told| told.awaiting_user());
        let mut open = asked.chain(last.map(|item| item.key()));
        let session = self.session.read(cx);
        open.any(|card| session.shows_card(card))
    }

    fn side_of_the_plate(
        &self,
        around: &Around<'_>,
        row: Bounds<Pixels>,
        window: &Window,
        cx: &App,
    ) -> Option<Side> {
        if around.is_a_score {
            return Some(Side::AtTheBar(row, px(around.lanes.left)));
        }
        if !self.is_a_card_in_the_chat(around.picture, cx) {
            return Some(Side::OverTheChat);
        }
        if around.beside.is_some() {
            return None;
        }
        let places = self.places.borrow();
        let last = around
            .plan
            .rows
            .last()
            .and_then(|row| places.get(&row.place()));
        let has_room = |last: &&Bounds<Pixels>| {
            last.bottom() + team::PLATE_ROOM <= window.viewport_size().height
        };
        Some(Side::Under(match last.filter(has_room) {
            Some(last) => row.union(last),
            None => row,
        }))
    }

    pub(super) fn plate(
        &self,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let (key, share) = self.plate.shown(window, cx)?;
        let member = around.picture.who(key)?;
        let row = *self.places.borrow().get(&Place::Member(key))?;
        if self.plate.leaves.is_none() && !row.contains(&window.mouse_position()) {
            return None;
        }
        let plate = match self.side_of_the_plate(around, row, window, cx)? {
            Side::OverTheChat => anchored()
                .attach(row, Anchor::TopLeft)
                .anchor(Anchor::TopRight)
                .offset(point(-space::S4, px(0.))),
            Side::Under(rows) => anchored()
                .attach(rows, Anchor::BottomLeft)
                .anchor(Anchor::TopLeft)
                .offset(point(px(text_left(0)), space::S1)),
            Side::AtTheBar(row, left) => anchored()
                .attach(row, Anchor::BottomLeft)
                .anchor(Anchor::TopLeft)
                .offset(point(left, space::S1)),
        };
        let plate = plate.child(div().opacity(share).child(body(member, around, cx)));
        Some(deferred(plate).into_any_element())
    }
}
