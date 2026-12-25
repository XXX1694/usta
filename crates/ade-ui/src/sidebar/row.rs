use std::sync::Arc;

use ade_core::{SessionId, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Hsla, Pixels, SharedString, TestSupportExt, Window,
    div,
};

use super::Sidebar;
use super::keys::Spot;
use crate::cockpit::{CockpitState, is_moving};
use crate::format::age;
use crate::lazy::lazy;
use crate::signal::{self, Flag, Told, mark, spoken};
use crate::surface::pointed_row;
use crate::tokens::{Type, mix, size, space, toc};
use crate::widgets::ROW_GROUP;
use crate::{fill, ids, session_menu};

const PLACE: &str = "sidebar";

pub(super) fn height(session: &TaskSession, state: &CockpitState) -> Pixels {
    let is_ready = Flag::of(session) == Some(Flag::Ready);
    let tells = is_ready && signal::line(session, state, time::now()).is_some();
    if is_moving(session) || tells {
        size::ROW_TWO.px()
    } else {
        size::ROW.px()
    }
}

fn line_id(session: &TaskSession) -> Option<ElementId> {
    let id = session.id;
    if session.waits_for_time(time::now()) {
        return Some(ids::sidebar_waiting(id));
    }
    match Flag::of(session)? {
        Flag::NeedsYou => Some(ids::sidebar_waiting(id)),
        Flag::ChecksFailed => Some(ids::sidebar_checks(id)),
        Flag::Stopped | Flag::Ready => None,
    }
}

fn second_line(session: &TaskSession, told: &Told, by_keyboard: bool, cx: &App) -> AnyElement {
    let said = told.line.clone().or_else(|| told.place.clone());
    let figures = told.figures.clone().filter(|_| by_keyboard);
    let row = h_flex()
        .min_w_0()
        .pl(size::ICON + space::S2)
        .gap(space::S2)
        .text_color(cx.theme().muted_foreground)
        .child(div().flex_1().min_w_0().truncate().children(said))
        .children(figures.map(|figures| div().flex_none().type_caption().tabular().child(figures)));
    match line_id(session) {
        Some(id) => row.id(id).test_support().into_any_element(),
        None => row.into_any_element(),
    }
}

impl Sidebar {
    pub(super) fn late_row(
        &self,
        session: &Arc<TaskSession>,
        height: Pixels,
        selected: bool,
        now: DateTime<Utc>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let here = self.walk.is_here(Spot::Session(session.id));
        let (sidebar, session) = (cx.entity(), Arc::clone(session));
        lazy(height, here, move |window, cx| {
            sidebar.update(cx, |sidebar, cx| {
                sidebar.session_row(&session, height, selected, now, window, cx)
            })
        })
        .into_any_element()
    }

    fn point_at(&mut self, id: SessionId, on: bool, cx: &mut Context<Self>) {
        self.light_its_line(id, on, cx);
        let over = match on {
            true => Some(id),
            false => self.over.filter(|over| *over != id),
        };
        if on {
            self.pointed = Some(id);
        }
        if self.over != over {
            self.over = over;
            cx.notify();
        }
    }

    fn session_row(
        &mut self,
        session: &Arc<TaskSession>,
        height: Pixels,
        selected: bool,
        now: DateTime<Utc>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = session.id;
        let spot = Spot::Session(id);
        let near = self.walk.is_here(spot) && self.walk.holds(window, cx);
        let sidebar = cx.entity();
        let pointed = move |on: bool, cx: &mut App| {
            sidebar.update(cx, |view, cx| view.point_at(id, on, cx));
        };
        let row = pointed_row(ids::sidebar_session(id), selected, pointed, window, cx);
        if near {
            self.pointed = Some(id);
        }
        let under = match selected {
            true => fill::hover(cx),
            false => mix(cx.theme().background, fill::hover(cx), toc::HOVERED),
        };
        let more = (self.pointed == Some(id)).then(|| self.more(id, near, under));
        let told = Told::of(session, self.cockpit.read(cx).state(), now);
        let is_lit = selected || is_moving(session) || Flag::of(session) == Some(Flag::Ready);
        let theme = cx.theme();
        let is_near = near || self.over == Some(id);
        let has_an_age = !session.is_active() && !is_near;
        let age = has_an_age.then(|| ended_age(session, now, cx));
        let title = h_flex()
            .w_full()
            .min_w_0()
            .gap(space::S2)
            .text_color(match is_lit {
                true => theme.foreground,
                false => theme.muted_foreground,
            })
            .when(is_lit, |title| title.font_medium())
            .child(mark(session, selected, PLACE, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(told.title.clone())
                    .test_text(told.title.clone()),
            )
            .children(age)
            .when(is_near, |title| title.child(div().flex_none().w(size::KEY)));
        let has_a_line = height > size::ROW;
        let second = has_a_line.then(|| second_line(session, &told, near, cx));
        let menu = session_menu::menu(&self.cockpit, id);
        self.walkable(row, spot, spoken(session), cx)
            .group(ROW_GROUP)
            .h(height)
            .pr(space::S2)
            .type_meta()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(
                        v_flex()
                            .id(ids::session_words(PLACE, id))
                            .w_full()
                            .child(title)
                            .children(second)
                            .tooltip(told.card()),
                    )
                    .children(more),
            )
            .test_support()
            .map(|row| self.walk.stop(spot, row))
            .context_menu(menu)
            .occlude(true)
            .into_any_element()
    }

    fn more(&self, id: SessionId, near: bool, under: Hsla) -> Div {
        session_menu::more(&self.cockpit, id, PLACE)
            .absolute()
            .top_0()
            .right_0()
            .h(size::META_LINE)
            .items_center()
            .pl(space::S1)
            .bg(under)
            .when(!near, |more| {
                more.invisible()
                    .group_hover(ROW_GROUP, |more| more.visible())
            })
    }
}

fn ended_age(session: &TaskSession, now: DateTime<Utc>, cx: &App) -> impl IntoElement + use<> {
    let said = SharedString::from(age(session.updated_at, now));
    div()
        .flex_none()
        .type_caption()
        .text_color(cx.theme().muted_foreground)
        .child(said.clone())
        .test_text(said)
}
