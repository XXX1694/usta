use ade_core::{Project, SessionId, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, SharedString, Stateful, TestSupportExt, Window, div,
    relative,
};

use super::keys::{Acts, Keys, Spot};
use super::rows::{clock, first_of};
use super::{Entry, PLACE};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::lazy::{Lazy, lazy};
use crate::motion::hover_fill;
use crate::session_menu;
use crate::signal::{Flag, Told, mark, spoken};
use crate::tokens::{Type, home, radius, size, space};
use crate::widgets::ROW_GROUP;
use crate::{ids, sidebar::quiet_logo};

pub(super) fn line_frame(
    id: ElementId,
    keys: &Keys,
    spot: Spot,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let (shown, track) = hover_fill(&id, fill::hover(cx), window, cx);
    let keys = keys.clone();
    h_flex()
        .id(id)
        .group(ROW_GROUP)
        .relative()
        .h(size::ROW_LG)
        .ml(-(home::SIGNS + space::S2))
        .pl(space::S2)
        .mr(-space::S2)
        .pr(space::S2)
        .rounded(radius::LG)
        .bg(shown)
        .on_hover(move |on, window, cx| {
            track(on, window, cx);
            if *on {
                keys.point_at(spot, cx);
            }
        })
}

pub(super) fn sign(sign: impl IntoElement) -> Div {
    h_flex()
        .flex_none()
        .h_full()
        .w(home::SIGNS)
        .items_center()
        .child(sign)
}

pub(super) fn named(name: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .w(relative(home::TITLE_SHARE))
        .min_w_0()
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
    of: Option<(SessionId, &'static str)>,
    acts: Acts,
    said: Option<AnyElement>,
) -> Div {
    let near = acts == Acts::Shown;
    let more = of
        .filter(|_| acts != Acts::Unasked)
        .map(|(id, place)| session_menu::more(cockpit, id, place));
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

pub(super) fn session_line(
    cockpit: &Entity<Cockpit>,
    entry: &Entry,
    keys: &Keys,
    cx: &App,
) -> Lazy {
    let here = keys.is_here(Spot::Session(entry.session.id), cx);
    let (cockpit, entry, keys) = (cockpit.clone(), entry.clone(), keys.clone());
    lazy(size::ROW_LG, here, move |window, cx| {
        whole_line(&cockpit, &entry.session, &keys, time::now(), window, cx)
    })
}

fn whole_line(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    keys: &Keys,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = session.id;
    let spot = Spot::Session(id);
    let told = Told::of(session, cockpit.read(cx).state(), now);
    let asks = Flag::of(session) == Some(Flag::NeedsYou);
    let said = told.line.clone().or_else(|| first_of(&session.prompt));
    let acts = keys.acts(spot, window, cx);
    let entered = cockpit.clone();
    let press = move |_: &mut Window, cx: &mut App| {
        entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    };
    let bright = cx.theme().foreground;
    let row = h_flex().id(ids::session_menu(PLACE, id)).size_full();
    let row = keys
        .walkable(row, spot, spoken(session), press, cx)
        .cursor_pointer()
        .child(sign(mark(session, false, false, PLACE, cx)))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(space::S4)
                .child(named(told.title.clone()))
                .child(beside(said, cx).when(asks, |said| said.text_color(bright)))
                .child(last_place(
                    cockpit,
                    Some((id, PLACE)),
                    acts,
                    clock(session, now, cx),
                )),
        )
        .tooltip(told.card())
        .test_support()
        .map(|row| keys.stop(spot, row, cx))
        .context_menu(session_menu::menu(cockpit, id))
        .occlude(true);
    let opened = cockpit.clone();
    line_frame(ids::home_card(id), keys, spot, window, cx)
        .cursor_pointer()
        .on_click(move |_, _, cx| opened.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
        .child(row)
        .test_support()
        .into_any_element()
}

pub(super) fn logo(project: &Project, cx: &App) -> Div {
    quiet_logo(project.stack.as_deref(), cx)
}
