use std::collections::HashMap;

use ade_core::team::Member;
use ade_core::{EventId, Party, Picture, Standing, Word, WordKind};
use ade_draw::Point as Spot;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, Pixels, Role as Aria, SharedString, TestSupportExt,
    Window, div, px, relative, rgb,
};

use super::TeamView;
use super::eye::Eye;
use super::paint::{Mark, line, on_the_way, sketch};
use super::who::{Cast, ink, mark};
use super::words::{self, MAIN};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::theme::drawn;
use crate::tokens::{Type, radius, size, space, team};
use crate::widgets::mono;

type Key = Option<EventId>;

const UNDER_A_SIGN: f32 = 10.0;
const HALF_A_SIGN: f32 = 7.0;
const FIRST_LINE: f32 = 15.0;

pub(super) fn in_order(picture: &Picture) -> Vec<(&Member, usize)> {
    fn under<'a>(
        picture: &'a Picture,
        key: Key,
        depth: usize,
        found: &mut Vec<(&'a Member, usize)>,
    ) {
        for member in picture.launched_by(key) {
            if found.len() > picture.members.len() {
                return;
            }
            found.push((member, depth));
            under(picture, member.key(), depth + 1, found);
        }
    }
    let mut found = vec![(&picture.main, 0)];
    under(picture, None, 1, &mut found);
    found
}

struct Plan {
    row: f32,
    middle: f32,
    places: HashMap<Key, (usize, usize)>,
}

impl Plan {
    fn of(rows: &[(&Member, usize)], row: Pixels) -> Self {
        let row = f32::from(row);
        let is_compact = row < f32::from(team::ROW);
        let places = rows.iter().enumerate();
        Self {
            row,
            middle: if is_compact { row / 2.0 } else { FIRST_LINE },
            places: places
                .map(|(at, (member, depth))| (member.key(), (at, *depth)))
                .collect(),
        }
    }

    fn spot(&self, key: Key) -> Option<Spot> {
        let (at, depth) = *self.places.get(&key)?;
        let x = f32::from(space::S2) + depth as f32 * team::LANE + f32::from(team::SLOT) / 2.0;
        Some(Spot::new(x, at as f32 * self.row + self.middle))
    }

    fn branch(&self, from: Key, to: Key) -> Option<Vec<Spot>> {
        let (outer, inner) = (self.spot(from)?, self.spot(to)?);
        Some(vec![
            Spot::new(outer.x, outer.y + UNDER_A_SIGN),
            Spot::new(outer.x, inner.y),
            Spot::new(inner.x - HALF_A_SIGN, inner.y),
        ])
    }

    fn way(&self, from: Key, to: Key, picture: &Picture) -> Option<Vec<Spot>> {
        let launcher = |key: Key| picture.who(key).and_then(Member::launched_by);
        if to.is_some() && launcher(to) == from {
            return self.branch(from, to);
        }
        if from.is_some() && launcher(from) == to {
            let mut back = self.branch(to, from)?;
            back.reverse();
            return Some(back);
        }
        let mut out = self.branch(launcher(from), from)?;
        out.reverse();
        out.truncate(2);
        let inward = self.branch(launcher(to), to)?;
        out.extend(inward.into_iter().skip(1));
        Some(out)
    }
}

pub(super) fn is_tight(picture: &Picture, window: &Window) -> bool {
    let asks = |member: &Member| member.standing() == Standing::AsksYou;
    let is_low = window.viewport_size().height < team::LOW;
    let gives_room_to_a_question = is_low && picture.members.iter().any(asks);
    picture.members.len() >= team::CROWD || gives_room_to_a_question
}

pub(super) fn travels(word: &Word) -> Option<(Key, Key)> {
    let key = |party: &Party| match party {
        Party::Main => Some(None),
        Party::Member(key) => Some(Some(*key)),
        Party::You | Party::Stranger(_) => None,
    };
    (word.kind != WordKind::Fault).then_some(())?;
    Some((key(&word.from)?, key(&word.to)?))
}

fn wire(standing: Standing, cx: &App) -> Hsla {
    match standing {
        Standing::Starts | Standing::Works | Standing::Waits => cx.theme().ring,
        Standing::AsksYou => fill::waiting(cx),
        Standing::Done | Standing::Failed | Standing::Left => rgb(drawn::EDGE).into(),
    }
}

fn wires(plan: &Plan, picture: &Picture, eye: &Eye<'_>, cx: &App) -> Vec<Mark> {
    let mut marks = Vec::new();
    let quiet: Hsla = rgb(drawn::EDGE).into();
    let rank = |member: &&Member| match member.standing() {
        Standing::AsksYou => 2,
        standing if standing.is_open() => 1,
        _ => 0,
    };
    let mut members: Vec<&Member> = picture.members.iter().collect();
    members.sort_by_key(rank);
    for member in members {
        let Some(points) = plan.branch(member.launched_by(), member.key()) else {
            continue;
        };
        let shown = member
            .key()
            .map_or(1.0, |key| eye.share(key, member.began(), team::ARRIVES));
        let ink = wire(member.standing(), cx);
        marks.push(Mark::Line {
            points: points.clone(),
            ink: quiet,
            shown,
            dashed: false,
        });
        if ink != quiet {
            marks.push(Mark::Line {
                points,
                ink,
                shown,
                dashed: false,
            });
        }
    }
    for word in &picture.words {
        let share = eye.share(word.id(), word.at, team::TRAVEL);
        let Some((from, to)) = travels(word).filter(|_| share < 1.0) else {
            continue;
        };
        if let Some(way) = plan.way(from, to, picture) {
            marks.push(line(
                way.clone(),
                cx.theme().foreground.opacity(1.0 - share),
            ));
            marks.extend(on_the_way(&way, share, cx.theme().foreground));
        }
    }
    marks
}

pub(super) fn doing(member: &Member, cast: &Cast, cx: &App) -> Div {
    let said = words::now(member, cast);
    let tint = match member.standing() {
        Standing::AsksYou => Some(fill::waiting(cx)),
        Standing::Failed => Some(cx.theme().danger),
        _ => None,
    };
    h_flex()
        .min_w_0()
        .gap(space::S1)
        .type_meta()
        .text_color(tint.unwrap_or(cx.theme().muted_foreground))
        .child(match &said.code {
            Some(_) => div().flex_none().child(SharedString::from(said.text)),
            None => div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(said.text)),
        })
        .children(said.code.map(|code| mono(code, cx).min_w_0().truncate()))
}

pub(super) fn title_of(member: &Member, cast: &Cast) -> String {
    match (member.is_main(), member.task().is_empty()) {
        (true, _) => MAIN.to_owned(),
        (false, true) => cast.name(member.key()),
        (false, false) => member.task().to_owned(),
    }
}

fn clock(member: &Member, eye: &Eye<'_>, cx: &App) -> Option<Div> {
    let is_quiet = member.is_main() || (member.is_open() && cx.reduce_motion() && !eye.is_a_film());
    (!is_quiet).then(|| {
        div()
            .flex_none()
            .min_w(team::TIME)
            .text_right()
            .type_note()
            .text_color(cx.theme().muted_foreground)
            .child(SharedString::from(words::span(member.worked(eye.at))))
    })
}

impl TeamView {
    fn member_row(
        &self,
        (member, depth): (&Member, usize),
        height: Pixels,
        (picture, cast): (&Picture, &Cast),
        eye: &Eye<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = member.key();
        let is_compact = height < team::ROW;
        let is_alone = picture.members.len() < 2;
        let line = if is_compact { height } else { size::TITLE_LINE };
        let shown = key.map_or(1.0, |key| eye.share(key, member.began(), team::ARRIVES));
        let is_live = member.is_open();
        let title = div()
            .min_w_0()
            .truncate()
            .type_body()
            .text_color(if is_live {
                cx.theme().foreground
            } else {
                fill::soft(cx)
            })
            .when(is_live, |title| title.font_medium())
            .child(SharedString::from(title_of(member, cast)));
        let name = (!member.is_main() && !is_alone).then(|| {
            div()
                .flex_none()
                .type_meta()
                .text_color(fill::idle(cx))
                .child(SharedString::from(cast.short(key)))
        });
        let body = if is_compact {
            h_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(space::S3)
                .child(title.flex_1())
                .when(!is_told_by_its_look(member), |line| {
                    line.child(doing(member, cast, cx).max_w(relative(0.45)))
                })
        } else {
            v_flex().flex_1().min_w_0().child(title.w_full()).child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .gap(space::S2)
                    .children(name)
                    .child(doing(member, cast, cx).flex_1()),
            )
        };
        let hover = fill::hover(cx);
        let left = space::S2 + px(depth as f32 * team::LANE);
        let row = h_flex()
            .id(ids::team_member(key))
            .relative()
            .w_full()
            .h(height)
            .when(!is_compact, |row| row.items_start().pt(space::S1))
            .pl(left)
            .pr(space::S2)
            .gap(space::S2)
            .rounded(radius::MD)
            .opacity(shown)
            .role(Aria::Button)
            .aria_label(format!(
                "{}, {}",
                title_of(member, cast),
                words::now(member, cast).whole()
            ))
            .hover(move |row| row.bg(hover))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.open_member(key, cx)))
            .child(mark(member, is_alone, line, cx))
            .child(body)
            .children(clock(member, eye, cx).map(|clock| clock.line_height(line)))
            .children(
                self.walk
                    .is_here(key)
                    .then(|| self.walk.sight_in(&self.rows)),
            );
        let row = match self.walk.is_focused(window) && self.walk.is_here(key) {
            true => self.walk.stop(key, row.keyboard_ring(cx)),
            false => self.walk.stop(key, row),
        };
        row.test_support().into_any_element()
    }

    pub(super) fn tree(
        &self,
        picture: &Picture,
        cast: &Cast,
        eye: &Eye<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let rows = in_order(picture);
        let height = match is_tight(picture, window) {
            true => team::COMPACT,
            false => team::ROW,
        };
        let plan = Plan::of(&rows, height);
        let marks = wires(&plan, picture, eye, cx);
        let whole = height * rows.len() as f32;
        let drawn = rows
            .iter()
            .map(|row| self.member_row(*row, height, (picture, cast), eye, window, cx));
        let tree = v_flex()
            .relative()
            .flex_none()
            .w_full()
            .h(whole)
            .children(drawn)
            .child(sketch(move |_| marks));
        v_flex()
            .size_full()
            .child(
                div()
                    .id(ids::TEAM_ROWS)
                    .flex_none()
                    .w_full()
                    .max_h(relative(team::TREE_SHARE))
                    .overflow_y_scroll()
                    .track_scroll(&self.rows)
                    .child(tree),
            )
            .children(self.shared_files(picture, cx))
            .child(self.feed(picture, cast, eye, cx))
            .into_any_element()
    }
}

fn is_told_by_its_look(member: &Member) -> bool {
    member.standing() == Standing::Done
}

pub(super) fn state_ink(member: &Member, cx: &App) -> Hsla {
    ink(member.standing(), cx)
}
