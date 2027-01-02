use std::time::Instant;

use ade_bridge::readiness::Account;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Hsla, PathBuilder, Pixels, Role, SharedString, TestSupportExt, Window,
    canvas, div, point,
};

use super::Now;
use crate::cockpit::Cockpit;
use crate::motion::{Edge, now};
use crate::readiness::words;
use crate::theme::layout;
use crate::tokens::{Type, size, space, welcome};
use crate::widgets::dot;
use crate::{fill, ids};

const PLACES: [Now; 3] = [Now::Claude, Now::Account, Now::Project];
const CORNERS: [(f32, f32); 3] = [(0.18, 0.54), (0.41, 0.77), (0.84, 0.25)];

#[derive(Clone, Debug, PartialEq, Eq)]
struct Place {
    name: SharedString,
    done: bool,
    unsure: bool,
    since: Option<Instant>,
}

pub(super) struct Path([Place; 3]);

impl Path {
    pub(super) fn of(cockpit: &Cockpit) -> Self {
        let readiness = cockpit.readiness();
        let project = cockpit.first_project().map(|project| &project.name);
        let place = |name: Option<SharedString>, else_named: &'static str| Place {
            done: name.is_some(),
            name: name.unwrap_or(else_named.into()),
            unsure: false,
            since: None,
        };
        let mut account = place(words::account_there(readiness), say::home::account());
        account.unsure = account.done && matches!(readiness.account, Account::Unknown(_));
        Self([
            place(words::claude_there(readiness), "Claude Code"),
            account,
            place(
                project.map(|name| name.clone().into()),
                say::home::project(),
            ),
        ])
    }

    pub(super) fn follow(&mut self, new: Self, cx: &App) {
        let old = std::mem::replace(&mut self.0, new.0);
        for (place, was) in self.0.iter_mut().zip(old) {
            place.since = match place.done && !was.done {
                true => Some(now(cx)),
                false => was.since,
            };
        }
    }

    pub(super) fn draw(&self, now: Now, window: &Window, cx: &App) -> AnyElement {
        let drawn = self
            .0
            .each_ref()
            .map(|place| Edge::shown(place.done, place.since, window, cx).opened);
        self.drawn(now, drawn, cx)
    }

    fn drawn(&self, now: Now, drawn: [f32; 3], cx: &App) -> AnyElement {
        let lanes = self
            .0
            .iter()
            .zip(PLACES)
            .zip(drawn)
            .map(|((place, at), drawn)| lane(place, at == now, drawn, cx));
        h_flex()
            .id(ids::WELCOME_PATH)
            .role(Role::List)
            .aria_label(say::home::steps_to_the_first_answer())
            .gap(space::S2)
            .children(lanes)
            .test_support()
            .into_any_element()
    }
}

pub(crate) fn samples(cx: &App) -> Vec<AnyElement> {
    let place = |name: &'static str, done| Place {
        name: name.into(),
        done,
        unsure: false,
        since: None,
    };
    let claude = place("Claude Code 2.1.357", true);
    let unsure = Place {
        unsure: true,
        ..place(say::readiness::account_not_checked(), true)
    };
    let steps = [
        (
            Now::Claude,
            [
                place("Claude Code", false),
                place(say::home::account(), false),
                place(say::home::project(), false),
            ],
        ),
        (
            Now::Account,
            [
                claude.clone(),
                place(say::home::account(), false),
                place(say::home::project(), false),
            ],
        ),
        (
            Now::Project,
            [
                claude.clone(),
                place("Claude Pro", true),
                place(say::home::project(), false),
            ],
        ),
        (
            Now::Project,
            [claude, unsure, place(say::home::project(), false)],
        ),
    ];
    steps
        .into_iter()
        .map(|(now, places)| {
            let drawn = places.each_ref().map(|place| f32::from(place.done));
            Path(places).drawn(now, drawn, cx)
        })
        .collect()
}

fn lane(place: &Place, now: bool, drawn: f32, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let ink = match (now, place.done) {
        (true, _) => theme.foreground,
        (false, true) => theme.muted_foreground,
        (false, false) => fill::idle(cx),
    };
    let rule = div()
        .relative()
        .w_full()
        .h(layout::HAIRLINE)
        .bg(if now { theme.input } else { theme.border })
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .h_full()
                .w(gpui_kit::relative(drawn))
                .bg(theme.ring),
        );
    let spoken = match (place.unsure, place.done) {
        (true, _) => place.name.to_string(),
        (false, true) => format!("{}, {}", place.name, say::home::step_done()),
        (false, false) => format!("{}, {}", place.name, say::home::step_to_do()),
    };
    let sign = match place.unsure {
        true => not_checked(fill::idle(cx)),
        false => tick(drawn, theme.success),
    };
    v_flex()
        .id(ids::welcome_place(&place.name))
        .role(Role::ListItem)
        .aria_label(spoken)
        .min_w(welcome::LANE)
        .max_w(welcome::LANE_MOST)
        .gap(space::S2)
        .child(rule)
        .child(
            h_flex().gap(space::S2).child(sign).child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .text_color(ink)
                    .child(place.name.clone()),
            ),
        )
        .test_support()
}

fn not_checked(ink: Hsla) -> Div {
    h_flex()
        .flex_none()
        .size(size::ICON_SM)
        .justify_center()
        .child(dot(ink))
}

fn tick(drawn: f32, ink: Hsla) -> Div {
    let side = size::ICON_SM;
    div().flex_none().size(side).child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let at = |(x, y): (f32, f32)| {
                    point(bounds.origin.x + side * x, bounds.origin.y + side * y)
                };
                if let Some(path) = stroke(drawn, at) {
                    window.paint_path(path, ink);
                }
            },
        )
        .size_full(),
    )
}

fn stroke(
    drawn: f32,
    at: impl Fn((f32, f32)) -> gpui_kit::Point<Pixels>,
) -> Option<gpui_kit::Path> {
    if drawn <= 0.0 {
        return None;
    }
    let [from, turn, to] = CORNERS;
    let part = |from: (f32, f32), to: (f32, f32), share: f32| {
        let share = share.clamp(0.0, 1.0);
        (
            from.0 + (to.0 - from.0) * share,
            from.1 + (to.1 - from.1) * share,
        )
    };
    let mut path = PathBuilder::stroke(welcome::TICK);
    path.move_to(at(from));
    path.line_to(at(part(from, turn, drawn / welcome::TICK_TURNS)));
    if drawn > welcome::TICK_TURNS {
        let rest = (drawn - welcome::TICK_TURNS) / (1.0 - welcome::TICK_TURNS);
        path.line_to(at(part(turn, to, rest)));
    }
    path.build().ok()
}
