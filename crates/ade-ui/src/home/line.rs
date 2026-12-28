use ade_core::{AgentStatus, Project, SessionId, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, MouseButton, Pixels, SharedString, Stateful, Window,
    div,
};

use super::keys::{Acts, Keys, Spot};
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::format::age;
use crate::motion::{hover_fill, pressing};
use crate::session_menu;
use crate::sidebar::quiet_logo;
use crate::tokens::{Type, home, radius, space};
use crate::widgets::ROW_GROUP;

pub(super) fn line_frame(
    id: ElementId,
    height: Pixels,
    keys: &Keys,
    spot: Spot,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let (shown, track) = hover_fill(&id, fill::hover(cx), window, cx);
    let press = pressing(&id, window, cx);
    keys.shows_the_press(spot, &press, cx);
    let (is_down, lifted, left) = (press.is_down(cx), press.clone(), press);
    let pressed = fill::pressed(cx);
    let keys = keys.clone();
    h_flex()
        .id(id)
        .group(ROW_GROUP)
        .relative()
        .h(height)
        .ml(-(home::SIGNS + space::S2))
        .pl(space::S2)
        .mr(-space::S2)
        .pr(space::S2)
        .rounded(radius::LG)
        .bg(if is_down { pressed } else { shown })
        .capture_any_mouse_up(move |event, _, cx| {
            if event.button == MouseButton::Left {
                lifted.set(false, cx);
            }
        })
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| left.set(false, cx))
        .on_hover(move |on, window, cx| {
            track(on, window, cx);
            if *on {
                keys.point_at(spot, cx);
            }
        })
}

pub(super) fn under_a_card(is_under_a_card: bool) -> Pixels {
    match is_under_a_card {
        true => home::UNDER_A_CARD,
        false => Pixels::ZERO,
    }
}

pub(super) fn sign(sign: impl IntoElement) -> Div {
    h_flex()
        .flex_none()
        .h_full()
        .w(home::SIGNS)
        .items_center()
        .child(sign)
}

pub(super) fn named(name: impl Into<SharedString>, width: Pixels) -> Div {
    div()
        .flex_none()
        .w(width)
        .truncate()
        .type_body()
        .font_medium()
        .child(name.into())
}

pub(super) fn beside(words: Option<SharedString>, cx: &App) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .children(words)
}

pub(super) fn last_place(
    cockpit: &Entity<Cockpit>,
    (id, place): (SessionId, &'static str),
    acts: Acts,
    said: Option<AnyElement>,
) -> Div {
    let near = acts == Acts::Shown;
    let more = (acts != Acts::Unasked).then(|| session_menu::more(cockpit, id, place));
    h_flex()
        .relative()
        .flex_none()
        .min_w(home::AGE)
        .h_full()
        .justify_end()
        .child(
            div()
                .when(near && more.is_some(), |said| said.invisible())
                .when(more.is_some(), |said| {
                    said.group_hover(ROW_GROUP, |said| said.invisible())
                })
                .children(said),
        )
        .children(more.map(|more| {
            more.absolute()
                .right(-space::S0_5)
                .top_0()
                .bottom_0()
                .items_center()
                .when(!near, |more| {
                    more.invisible()
                        .group_hover(ROW_GROUP, |more| more.visible())
                })
        }))
}

pub(super) fn when(session: &TaskSession, now: DateTime<Utc>) -> SharedString {
    let works = HomeKey::of(session) == HomeKey::Working;
    let rests = session.agent_status != AgentStatus::NeedsYou;
    let since = match works {
        true => session.turn_started_at,
        false => session.rested_at.filter(|_| rests),
    };
    let since = since.unwrap_or(session.updated_at);
    age(since, now).into()
}

pub(super) fn clock(said: SharedString, cx: &App) -> AnyElement {
    let clock = div()
        .type_meta()
        .tabular()
        .text_color(fill::idle(cx))
        .child(said.clone())
        .test_text(said);
    clock.into_any_element()
}

pub(super) fn under_the_pointer(acts: Acts, button: Button) -> Div {
    div()
        .flex_none()
        .when(acts != Acts::Shown, |button| {
            button
                .invisible()
                .group_hover(ROW_GROUP, |button| button.visible())
        })
        .child(button)
}

pub(super) fn logo(project: &Project, cx: &App) -> Div {
    quiet_logo(project.stack.as_deref(), cx)
}
