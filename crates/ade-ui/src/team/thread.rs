use std::collections::HashMap;

use ade_core::team::Member;
use ade_core::{EventId, Party, Picture, Standing, Word, WordKind};
use ade_draw::Point as Spot;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Hsla, Role as Aria, SharedString, TestSupportExt, Window, div, px,
    rgb,
};

use super::TeamView;
use super::eye::Eye;
use super::feed::{is_wanted, names, told_ink};
use super::lanes::Lanes;
use super::paint::{Mark, line, on_the_way, sketch};
use super::tree::{doing, title_of};
use super::who::{Cast, mark, sign};
use super::words::{self, since, told};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::theme::drawn;
use crate::tokens::{Type, radius, size, space, team};

type Key = Option<EventId>;

const KNOT: f32 = 3.0;
const BESIDE: f32 = 5.0;

fn width(lanes: &Lanes) -> f32 {
    let lanes = lanes.count().min(team::THREADS_MOST);
    lanes as f32 * team::THREAD
}

fn across(lane: usize) -> f32 {
    let lane = lane.min(team::THREADS_MOST - 1);
    f32::from(space::S2) + lane as f32 * team::THREAD
}

fn down(row: usize) -> f32 {
    let row = row as f32;
    let step = f32::from(team::WORD + space::S1);
    row * step + f32::from(space::S0_5 + size::META_LINE / 2.)
}

fn thread_ink(member: Option<&Member>, is_open: bool, cx: &App) -> Hsla {
    match member.map(Member::standing) {
        _ if !is_open => rgb(drawn::EDGE).into(),
        Some(Standing::AsksYou) => fill::waiting(cx),
        Some(Standing::Starts | Standing::Works) => cx.theme().ring,
        _ => cx.theme().ring.opacity(0.45),
    }
}

fn threads(lanes: &Lanes, picture: &Picture, open: &[Key], eye: &Eye<'_>, cx: &App) -> Vec<Mark> {
    let mut marks = Vec::new();
    let count = picture.words.len();
    let quiet: Hsla = rgb(drawn::EDGE).into();
    for run in lanes.runs() {
        let is_open = run.until.is_none();
        let own_row = open.iter().position(|key| *key == run.who);
        let end = match (run.until, own_row) {
            (Some(until), _) => until,
            (None, Some(at)) => count + at,
            (None, None) => continue,
        };
        let x = across(run.lane);
        let ink = match run.who {
            None => quiet,
            who => thread_ink(picture.who(who), is_open, cx),
        };
        marks.push(line(
            vec![Spot::new(x, down(run.from)), Spot::new(x, down(end))],
            ink,
        ));
    }
    for (row, word) in picture.words.iter().enumerate() {
        let lane = |party: &Party| match party {
            Party::Main => Some(0),
            Party::Member(key) => lanes.lane_at(Some(*key), row),
            Party::You | Party::Stranger(_) => None,
        };
        let y = down(row);
        let share = eye.share(word.id(), word.at, team::TRAVEL);
        let ink = match word.kind {
            WordKind::Message => cx.theme().muted_foreground,
            _ => quiet,
        };
        let from = lane(&word.from).map(across);
        if let (Some(from), Some(to)) = (from, lane(&word.to).map(across))
            && word.kind != WordKind::Fault
        {
            let edge = if from < to { to - BESIDE } else { to + BESIDE };
            let way = vec![Spot::new(from, y), Spot::new(edge, y)];
            marks.push(Mark::Line {
                points: way.clone(),
                ink,
                shown: share,
                dashed: false,
            });
            if share >= 1.0 {
                marks.push(Mark::Head {
                    tip: Spot::new(edge, y),
                    from: Spot::new(from, y),
                    ink,
                });
            }
            marks.extend(on_the_way(&way, share, cx.theme().foreground));
        }
        if let Some(from) = from {
            let tint = match &word.from {
                Party::Member(key) => picture.member(*key).map(|member| sign(member).ink()),
                _ => Some(cx.theme().ring),
            };
            marks.push(Mark::Dot {
                at: Spot::new(from, y),
                radius: KNOT,
                ink: match word.kind {
                    WordKind::Fault => cx.theme().danger,
                    WordKind::Ask => fill::waiting(cx),
                    _ => tint.unwrap_or(quiet),
                },
            });
        }
    }
    marks
}

impl TeamView {
    fn told_row(
        &self,
        (row, word): (usize, &Word),
        (picture, cast): (&Picture, &Cast),
        eye: &Eye<'_>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let shown = eye.share(word.id(), word.at, team::ARRIVES);
        let dimmed = if is_wanted(word, self.only) {
            1.0
        } else {
            0.26
        };
        let key = match (&word.from, &word.to) {
            (Party::Member(key), _) | (_, Party::Member(key)) => Some(*key),
            _ => None,
        };
        let hover = fill::hover(cx);
        h_flex()
            .id(ids::team_word(word.id(), row))
            .w_full()
            .h(team::WORD)
            .items_start()
            .px(space::S2)
            .pt(space::S0_5)
            .gap(space::S3)
            .rounded(radius::MD)
            .opacity(shown * dimmed)
            .hover(move |row| row.bg(hover))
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
            .child(
                div()
                    .flex_none()
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(SharedString::from(since(picture, word.at))),
            )
            .when_some(key, |row, key| {
                row.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.open_member(Some(key), cx)))
            })
            .test_support()
            .into_any_element()
    }

    fn now_row(
        &self,
        member: &Member,
        (picture, cast): (&Picture, &Cast),
        eye: &Eye<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = member.key();
        let is_alone = picture.members.len() < 2;
        let hover = fill::hover(cx);
        let title = div()
            .w_full()
            .min_w_0()
            .truncate()
            .type_body()
            .font_medium()
            .text_color(cx.theme().foreground)
            .child(SharedString::from(title_of(member, cast)));
        let spent = (!member.is_main() && (eye.is_a_film() || !cx.reduce_motion()))
            .then(|| words::span(member.worked(eye.at)));
        let row = h_flex()
            .id(ids::team_member(key))
            .relative()
            .w_full()
            .h(team::WORD)
            .items_start()
            .px(space::S2)
            .gap(space::S2)
            .rounded(radius::MD)
            .role(Aria::Button)
            .aria_label(format!(
                "{}, {}",
                title_of(member, cast),
                words::now(member, cast).whole()
            ))
            .hover(move |row| row.bg(hover))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open_member(key, cx)))
            .child(mark(member, is_alone, size::TITLE_LINE, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(title)
                    .child(doing(member, cast, cx)),
            )
            .children(spent.map(|spent| {
                div()
                    .flex_none()
                    .type_note()
                    .line_height(size::TITLE_LINE)
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(spent))
            }))
            .children(
                self.walk
                    .is_here(key)
                    .then(|| self.walk.sight_in(&self.feed)),
            );
        let row = match self.walk.is_focused(window) && self.walk.is_here(key) {
            true => self.walk.stop(key, row.keyboard_ring(cx)),
            false => self.walk.stop(key, row),
        };
        row.test_support().into_any_element()
    }

    pub(super) fn thread(
        &self,
        picture: &Picture,
        cast: &Cast,
        eye: &Eye<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let lanes = Lanes::of(picture);
        let main = std::iter::once(&picture.main);
        let open: Vec<&Member> = picture
            .members
            .iter()
            .filter(|member| member.is_open())
            .chain(main)
            .collect();
        let keys: Vec<Key> = open.iter().map(|member| member.key()).collect();
        let marks = threads(&lanes, picture, &keys, eye, cx);
        let told = picture.words.iter().enumerate();
        let mut rows: Vec<AnyElement> = told
            .map(|word| self.told_row(word, (picture, cast), eye, cx))
            .collect();
        rows.extend(
            open.iter()
                .map(|member| self.now_row(member, (picture, cast), eye, window, cx)),
        );
        self.keep_the_end_in_sight(rows.len());
        let left = px(width(&lanes)) + space::S2;
        v_flex()
            .size_full()
            .child(self.feed_head(picture, cast, cx))
            .children(self.shared_files(picture, cx))
            .child(
                div()
                    .id(ids::TEAM_FEED)
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.feed)
                    .child(
                        v_flex()
                            .relative()
                            .flex_none()
                            .w_full()
                            .pl(left)
                            .pb(space::S4)
                            .gap(space::S1)
                            .children(rows)
                            .child(sketch(move |_| marks)),
                    ),
            )
            .into_any_element()
    }
}
