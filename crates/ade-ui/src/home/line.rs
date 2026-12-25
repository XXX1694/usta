use ade_core::{Project, SessionId, TaskSession, enclosed, time};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Pixels, SharedString, Stateful, TestSupportExt,
    Window, div,
};

use super::keys::{Acts, Keys, Spot};
use super::leaf::{Columns, Leaf};
use super::{Entry, PLACE};
use crate::cockpit::{Cockpit, HomeKey};
use crate::fill;
use crate::format::{age, is_now};
use crate::lazy::{Lazy, lazy};
use crate::motion::hover_fill;
use crate::session_menu;
use crate::signal::{Told, mark, spoken};
use crate::tokens::{Type, home, radius, size, space};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;
use crate::{ids, sidebar::quiet_logo};

const REVIEW: &str = "Review";

pub(super) fn line_frame(
    id: ElementId,
    height: Pixels,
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
        .h(height)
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

fn first_of(prompt: &str) -> Option<SharedString> {
    let mut lines = prompt.lines().map(str::trim);
    let first = lines.find(|line| !line.is_empty())?;
    Some(SharedString::from(first.to_owned()))
}

fn when(session: &TaskSession, now: DateTime<Utc>) -> Option<SharedString> {
    let works = HomeKey::of(session) == HomeKey::Working;
    let since = session.turn_started_at.filter(|_| works);
    let since = since.unwrap_or(session.updated_at);
    (!works || !is_now(since, now)).then(|| SharedString::from(age(since, now)))
}

pub(super) fn clock(session: &TaskSession, now: DateTime<Utc>, cx: &App) -> Option<AnyElement> {
    let steps = session
        .steps_now()
        .filter(|_| HomeKey::of(session) == HomeKey::Working);
    let steps = steps.map(|steps| format!("{}/{}", steps.done, steps.total).into());
    let said = steps.or_else(|| when(session, now))?;
    let clock = div()
        .type_meta()
        .tabular()
        .text_color(fill::idle(cx))
        .child(said.clone())
        .test_text(said);
    Some(clock.into_any_element())
}

fn said(entry: &Entry) -> Option<SharedString> {
    let told = entry.line.said().map(SharedString::from);
    told.or_else(|| first_of(&enclosed::told(&entry.session.prompt)))
}

pub(super) fn height(entry: &Entry, leaf: Leaf) -> Pixels {
    match leaf {
        Leaf::Plain if said(entry).is_some() => size::ROW_TWO.px(),
        _ => size::ROW_LG.px(),
    }
}

fn band(height: Pixels) -> (Pixels, Pixels) {
    match height > size::ROW_LG {
        true => {
            let words = size::TITLE_LINE + size::META_LINE;
            (size::TITLE_LINE.px(), (height - words) / 2.)
        }
        false => (height, Pixels::ZERO),
    }
}

pub(super) fn session_line(
    cockpit: &Entity<Cockpit>,
    entry: &Entry,
    height: Pixels,
    keys: &Keys,
    columns: Columns,
    cx: &App,
) -> Lazy {
    let here = keys.is_here(Spot::Session(entry.session.id), cx);
    let (cockpit, entry, keys) = (cockpit.clone(), entry.clone(), keys.clone());
    lazy(height, here, move |window, cx| {
        whole_line(&cockpit, &entry, height, &keys, columns, window, cx)
    })
}

fn in_one_line(told: &Told, said: Option<SharedString>, title: Pixels, cx: &App) -> Div {
    h_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(named(told.title.clone(), title).mr(space::S4))
        .child(beside(said, cx))
}

fn in_two_lines(told: &Told, said: Option<SharedString>, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let title = div().truncate().type_body().font_medium();
    let said = said.map(|said| div().truncate().type_meta().text_color(quiet).child(said));
    v_flex()
        .flex_1()
        .min_w_0()
        .child(title.child(told.title.clone()))
        .children(said)
}

fn whole_line(
    cockpit: &Entity<Cockpit>,
    entry: &Entry,
    height: Pixels,
    keys: &Keys,
    columns: Columns,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (session, line) = (&entry.session, &entry.line);
    let id = session.id;
    let now = time::now();
    let spot = Spot::Session(id);
    let told = Told::of(session, line, cockpit.read(cx));
    let said = said(entry);
    let acts = keys.acts(spot, window, cx);
    let entered = cockpit.clone();
    let press = move |_: &mut Window, cx: &mut App| {
        entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    };
    let words = match columns.leaf {
        Leaf::Annotated => in_one_line(&told, said, columns.title, cx),
        Leaf::Plain => in_two_lines(&told, said, cx),
    };
    let (lane, pad) = band(height);
    let row = h_flex().id(ids::session_menu(PLACE, id)).size_full();
    let row = keys
        .walkable(row, spot, spoken(session, line), press, cx)
        .cursor_pointer()
        .items_start()
        .py(pad)
        .gap(space::S4)
        .child(
            h_flex()
                .id(ids::session_words(PLACE, id))
                .flex_1()
                .min_w_0()
                .h_full()
                .items_start()
                .child(sign(mark(session, line.sign, false, PLACE, cx)).h(lane))
                .child(words)
                .tooltip(told.card()),
        )
        .children(
            review(cockpit, entry, keys, acts, cx)
                .map(|review| h_flex().flex_none().h(lane).child(review)),
        )
        .child(last_place(cockpit, (id, PLACE), acts, clock(session, now, cx)).h(lane))
        .test_support()
        .map(|row| keys.stop(spot, row, cx))
        .context_menu(session_menu::menu(cockpit, id))
        .occlude(true);
    let opened = cockpit.clone();
    line_frame(ids::home_card(id), height, keys, spot, window, cx)
        .cursor_pointer()
        .on_click(move |_, _, cx| opened.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
        .child(row)
        .test_support()
        .into_any_element()
}

fn review(
    cockpit: &Entity<Cockpit>,
    entry: &Entry,
    keys: &Keys,
    acts: Acts,
    cx: &App,
) -> Option<Div> {
    let id = entry.session.id;
    let is_ready = entry.section == HomeKey::Review;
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
