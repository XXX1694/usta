use ade_core::{AgentStatus, Project, SessionId, TaskSession};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, MouseButton, Pixels, SharedString, Stateful,
    TestSupportExt, Window, div,
};

use super::keys::{Acts, Keys, Spot};
use crate::cockpit::{Cockpit, HomeKey};
use crate::format::{age, is_now};
use crate::motion::{hover_fill, pressing};
use crate::pill::{Says, pill};
use crate::sidebar::quiet_logo;
use crate::surface::{
    Joint, beneath_an_island, beneath_an_island_that_waits, insets_of_what_waits,
};
use crate::tokens::{Type, home, radius, space};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids, session_menu};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sheet {
    Plain(Joint),
    Waits(SessionId),
}

pub(super) fn line_frame(
    id: ElementId,
    height: Pixels,
    keys: &Keys,
    spot: Spot,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    part_frame(id, Joint::Alone, height, keys, spot, window, cx)
}

pub(super) fn part_frame(
    id: ElementId,
    joint: Joint,
    height: Pixels,
    keys: &Keys,
    spot: Spot,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    island_frame(id, Sheet::Plain(joint), keys, spot, window, cx)
        .map(|frame| match joint.ends() {
            true => frame.h(height.round()),
            false => frame.h_full(),
        })
        .px(space::S2)
}

pub(super) fn on_a_sheet(joint: Joint, inside: impl IntoElement, cx: &App) -> Div {
    div()
        .relative()
        .w_full()
        .when(!joint.ends(), |sheet| sheet.h_full())
        .child(beneath_an_island(joint, cx))
        .child(div().relative().w_full().px(space::S2).child(inside))
}

pub(super) fn island_frame(
    id: ElementId,
    sheet: Sheet,
    keys: &Keys,
    spot: Spot,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let insets = insets_of_what_waits(cx);
    let (shown, track) = hover_fill(&id, insets.rest, window, cx);
    let press = pressing(&id, window, cx);
    keys.shows_the_press(spot, &press, cx);
    let (is_down, lifted, left) = (press.is_down(cx), press.clone(), press);
    let fill = if is_down { insets.pressed } else { shown };
    let beneath = match sheet {
        Sheet::Plain(joint) => beneath_an_island(joint, cx).into_any_element(),
        Sheet::Waits(session) => beneath_an_island_that_waits(ids::lit_on_home(session), false, cx)
            .test_support()
            .into_any_element(),
    };
    let plate = div().absolute().inset_0().bg(fill);
    let plate = match sheet {
        Sheet::Plain(Joint::Top) => plate.rounded_t(radius::XL),
        Sheet::Plain(Joint::Middle) => plate,
        Sheet::Plain(Joint::Bottom) => plate.rounded_b(radius::XL),
        Sheet::Plain(Joint::Alone) | Sheet::Waits(_) => plate.rounded(radius::XL),
    };
    let keys = keys.clone();
    h_flex()
        .id(id)
        .group(ROW_GROUP)
        .relative()
        .w_full()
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
        .child(beneath)
        .child(plate)
}

pub(super) fn with_room(room: Pixels, line: impl IntoElement) -> Div {
    div().flex_none().w_full().h(room).child(line)
}

pub(super) fn waits_said(session: &TaskSession, now: DateTime<Utc>) -> SharedString {
    let rests = session.agent_status != AgentStatus::NeedsYou;
    let since = session.rested_at.filter(|_| rests);
    let since = since.unwrap_or(session.updated_at);
    match is_now(since, now) {
        true => say::home::waits().into(),
        false => say::home::waits_for(age(since, now)).into(),
    }
}

pub(super) fn waits_for(session: &TaskSession, now: DateTime<Utc>, cx: &App) -> AnyElement {
    let id = ids::waits_on_home(session.id);
    pill(id, waits_said(session, now), Says::Waits, cx)
        .test_support()
        .into_any_element()
}

pub(super) fn sign(sign: impl IntoElement) -> Div {
    h_flex()
        .flex_none()
        .h_full()
        .w(home::SIGNS)
        .pl(space::S1)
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

pub(super) fn project_named(name: SharedString, stack: Option<&str>, cx: &App) -> Div {
    let said = div().min_w_0().truncate().child(name.clone());
    h_flex()
        .flex_1()
        .min_w_0()
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(quiet_logo(stack, cx))
        .child(said.test_text(name))
}

pub(super) fn place_of(session: &TaskSession, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
    let project = cockpit.read(cx).state().project_of(session);
    match project {
        Some(project) => project_named(project.name.clone().into(), project.stack.as_deref(), cx),
        None => div().flex_1(),
    }
}

pub(super) fn logo(project: &Project, cx: &App) -> Div {
    quiet_logo(project.stack.as_deref(), cx)
}
