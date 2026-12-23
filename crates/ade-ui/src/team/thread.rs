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
use crate::agent_look::Sign;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::theme::drawn;
use crate::tokens::{Type, radius, size, space, team};

type Key = Option<EventId>;

const FROM_NOW: &str = "Now, and back in time";
const KNOT: f32 = 3.0;
const BESIDE: f32 = 5.0;
const BELOW: f32 = 2.0;

#[derive(Clone, Copy)]
struct Room {
    pitch: f32,
    left: f32,
}

impl Room {
    fn of(lanes: &Lanes) -> Self {
        let count = lanes.count() as f32;
        let pitch = team::THREAD.min(team::THREADS_ROOM / count);
        Self {
            pitch,
            left: count * pitch + f32::from(space::S2),
        }
    }

    fn across(self, lane: usize) -> f32 {
        f32::from(space::S2) + lane as f32 * self.pitch
    }
}

pub(super) fn open_now<'a>(picture: &'a Picture, lanes: &Lanes) -> Vec<&'a Member> {
    let last = picture.words.len();
    let members = picture.members.iter().filter(|member| member.is_open());
    let mut open: Vec<&Member> = std::iter::once(&picture.main).chain(members).collect();
    open.sort_by_key(|member| lanes.lane_at(member.key(), last));
    open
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

fn threads(
    (lanes, room): (&Lanes, Room),
    picture: &Picture,
    open: &[Key],
    eye: &Eye<'_>,
    cx: &App,
) -> Vec<Mark> {
    let mut marks = Vec::new();
    let count = picture.words.len();
    let quiet: Hsla = rgb(drawn::EDGE).into();
    let told = |row: usize| down((open.len() + count).saturating_sub(row + 1));
    for run in lanes.runs() {
        let x = room.across(run.lane);
        let ink = match run.who {
            None => quiet,
            who => thread_ink(picture.who(who), run.until.is_none(), cx),
        };
        let began = match run.who {
            None => told(run.from),
            Some(_) => told(run.from) - team::THREAD_BEND,
        };
        let points = match run.until {
            Some(until) => {
                let word = picture.words.get(until);
                let fails = word.is_some_and(|word| word.kind == WordKind::Fault);
                let bend = if fails { 0.0 } else { team::THREAD_BEND };
                vec![Spot::new(x, told(until) + bend), Spot::new(x, began)]
            }
            None => {
                let Some(row) = open.iter().position(|key| *key == run.who) else {
                    continue;
                };
                let y = down(row) + BELOW;
                let beside = room.left + f32::from(space::S1);
                vec![Spot::new(beside, y), Spot::new(x, y), Spot::new(x, began)]
            }
        };
        marks.push(line(points, ink));
    }
    for (row, word) in picture.words.iter().enumerate() {
        let lane = |party: &Party| match party {
            Party::Main => Some(0),
            Party::Member(key) => lanes.lane_at(Some(*key), row),
            Party::You | Party::Stranger(_) => None,
        };
        let y = told(row);
        let share = eye.share(word.id(), word.at, team::TRAVEL);
        let ink = match word.kind {
            WordKind::Message => cx.theme().muted_foreground,
            _ => quiet,
        };
        let from = lane(&word.from).map(|lane| room.across(lane));
        if let (Some(from), Some(to)) = (from, lane(&word.to).map(|lane| room.across(lane)))
            && word.kind != WordKind::Fault
        {
            let edge = if from < to { to - BESIDE } else { to + BESIDE };
            let way = match word.kind {
                WordKind::Report => vec![
                    Spot::new(from, y + team::THREAD_BEND),
                    Spot::new(from, y),
                    Spot::new(to, y),
                ],
                _ if lanes.starts_at(&word.to, row) => vec![
                    Spot::new(from, y),
                    Spot::new(to, y),
                    Spot::new(to, y - team::THREAD_BEND),
                ],
                _ => vec![Spot::new(from, y), Spot::new(edge, y)],
            };
            let has_a_head = way.len() == 2;
            marks.push(Mark::Line {
                points: way.clone(),
                ink,
                shown: share,
                dashed: false,
            });
            if share >= 1.0 && has_a_head {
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
                Party::Member(key) => picture.member(*key).and_then(sign).map(Sign::ink),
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
        let open = open_now(picture, &lanes);
        let keys: Vec<Key> = open.iter().map(|member| member.key()).collect();
        let room = Room::of(&lanes);
        let marks = threads((&lanes, room), picture, &keys, eye, cx);
        let now = open
            .iter()
            .map(|member| self.now_row(member, (picture, cast), eye, window, cx));
        let told = picture.words.iter().enumerate().rev();
        let told = told.map(|word| self.told_row(word, (picture, cast), eye, cx));
        let rows: Vec<AnyElement> = now.chain(told).collect();
        v_flex()
            .size_full()
            .children(self.shared_files(picture, cx))
            .child(self.feed_head(FROM_NOW, picture, cast, cx))
            .child(
                div().relative().flex_1().min_h_0().w_full().child(
                    div()
                        .id(ids::TEAM_FEED)
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.feed)
                        .child(
                            v_flex()
                                .relative()
                                .flex_none()
                                .w_full()
                                .pl(px(room.left))
                                .pb(space::S4)
                                .gap(space::S1)
                                .children(rows)
                                .child(sketch(move |_| marks)),
                        ),
                ),
            )
            .into_any_element()
    }
}
