use ade_core::{Project, SessionId, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, SharedString, Stateful, TestSupportExt, Window, div,
    relative,
};

use super::keys::{Acts, Keys, Spot};
use super::{Entry, PLACE};
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::format::age;
use crate::lazy::{Lazy, lazy};
use crate::motion::hover_fill;
use crate::session_menu;
use crate::signal::{Flag, Told, mark, spoken};
use crate::tokens::{Type, home, radius, size, space};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;
use crate::{ids, sidebar::quiet_logo};

const JUST_NOW: &str = "now";
const REVIEW: &str = "Review";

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

fn first_of(prompt: &str) -> Option<SharedString> {
    let mut lines = prompt.lines().map(str::trim);
    let first = lines.find(|line| !line.is_empty())?;
    Some(SharedString::from(first.to_owned()))
}

fn when(session: &TaskSession, now: DateTime<Utc>) -> Option<SharedString> {
    let works = HomeKey::of(session) == HomeKey::Working;
    let since = session.turn_started_at.filter(|_| works);
    let said = age(since.unwrap_or(session.updated_at), now);
    (!works || said != JUST_NOW).then(|| SharedString::from(said))
}

fn clock(session: &TaskSession, now: DateTime<Utc>, cx: &App) -> Option<AnyElement> {
    let said = when(session, now)?;
    let clock = div()
        .type_meta()
        .tabular()
        .text_color(fill::idle(cx))
        .child(said.clone())
        .test_text(said);
    Some(clock.into_any_element())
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
        .gap(space::S4)
        .child(
            h_flex()
                .id(ids::session_words(PLACE, id))
                .flex_1()
                .min_w_0()
                .h_full()
                .child(sign(mark(session, false, false, PLACE, cx)))
                .child(named(told.title.clone()).mr(space::S4))
                .child(beside(said, cx).when(asks, |said| said.text_color(bright)))
                .tooltip(told.card()),
        )
        .children(review(cockpit, session, keys, acts, cx))
        .child(last_place(
            cockpit,
            (id, PLACE),
            acts,
            clock(session, now, cx),
        ))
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

fn review(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    keys: &Keys,
    acts: Acts,
    cx: &App,
) -> Option<Div> {
    let id = session.id;
    let is_ready = Flag::of(session) == Some(Flag::Ready);
    if !is_ready || acts == Acts::Unasked {
        return None;
    }
    let reviewer = cockpit.clone();
    let button = Button::new(ids::home_review(id))
        .label(REVIEW)
        .word(cx.theme().foreground, cx)
        .tab_stop(keys.is_here(Spot::Session(id), cx))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            reviewer.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
        });
    Some(under_the_pointer(acts, button))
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
