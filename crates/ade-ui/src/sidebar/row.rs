use ade_core::{SessionId, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Hsla, Pixels, SharedString, Stateful, TestSupportExt,
    Window, div, transparent_black,
};

use super::Sidebar;
use super::carried::CarriedSession;
use super::keys::Spot;
use super::lines::Row;
use super::moves::Plated;
use crate::figures::figures;
use crate::format::age;
use crate::lazy::lazy;
use crate::motion::{child, part_of, said_anew};
use crate::names::Script;
use crate::signal::{Sign, Told, mark, own, spoken};
use crate::surface::{Plates, chrome_row};
use crate::tokens::{Type, face, size, space, strip};
use crate::widgets::{ROW_GROUP, inline_icon};
use crate::{fill, ids, session_menu};

const PLACE: &str = "sidebar";

pub(crate) fn name_script() -> Script {
    Script::name(face::META.px())
}

fn room_for_a_line(sidebar: Pixels) -> Pixels {
    let edges = space::S2 * 2. + space::S3 + space::S2;
    let sign = size::ICON + space::S2;
    (sidebar - edges - sign).max(Pixels::ZERO)
}

pub(crate) fn room_for_a_name(sidebar: Pixels) -> Pixels {
    let state = size::ICON + space::S2;
    (room_for_a_line(sidebar) - state).max(Pixels::ZERO)
}

fn line_id(row: &Row) -> Option<ElementId> {
    let id = row.session.id;
    match row.line.sign {
        Sign::NeedsYou | Sign::Paused => Some(ids::sidebar_waiting(id)),
        Sign::Failed => Some(ids::sidebar_checks(id)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Look {
    pub(crate) selected: bool,
    pub(crate) near: bool,
    pub(crate) in_a_pair: bool,
}

fn second_line(row: &Row, look: Look, window: &Window, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let quiet = match look.selected || look.near {
        true => fill::idle_lit(cx),
        false => fill::idle(cx),
    };
    let sign = row.line.sign;
    let steps = row.line.steps;
    let steps = steps.map(|steps| SharedString::from(format!("{}/{}", steps.done, steps.total)));
    let width = |text: &str| Script::words(face::META.px()).reaches(text, window, cx);
    let taken = steps.as_ref().map(|steps| width(steps) + space::S2);
    let room = room_for_a_line(strip::POPOVER.px()) - taken.unwrap_or_default();
    let said = row.line.fitted(|said| width(said) <= room);
    let steps = steps.map(|steps| {
        div()
            .flex_none()
            .type_caption()
            .tabular()
            .text_color(quiet)
            .child(figures(ids::steps_of(PLACE, row.session.id), steps.clone()))
            .test_text(steps)
    });
    let line = h_flex()
        .min_w_0()
        .pl(size::ICON + space::S2)
        .gap(space::S2)
        .text_color(match sign.needs_me() {
            true => theme.foreground,
            false => quiet,
        })
        .child(
            said_anew(
                ids::said_now(PLACE, row.session.id),
                said.map(SharedString::from).unwrap_or_default(),
                |said, shown, _| {
                    let said = part_of(said, &shown);
                    div().truncate().child(said).into_any_element()
                },
            )
            .flex_1()
            .min_w_0(),
        )
        .children(steps);
    match line_id(row) {
        Some(id) => line.id(id).test_support().into_any_element(),
        None => line.into_any_element(),
    }
}

pub(crate) fn words(
    row: &Row,
    look: Look,
    now: DateTime<Utc>,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let (session, line) = (&row.session, &row.line);
    let theme = cx.theme();
    let is_bright = look.selected || line.sign.needs_me();
    let has_an_age = !session.is_active() && !look.near;
    let age = has_an_age.then(|| ended_age(session, now, cx));
    let title = h_flex()
        .w_full()
        .min_w_0()
        .gap(space::S2)
        .text_color(match line.sign {
            _ if is_bright => theme.foreground,
            Sign::Ended => theme.muted_foreground,
            _ => fill::control(cx),
        })
        .when(is_bright, |title| title.font_medium())
        .child(own(session.id, PLACE))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(row.name.clone())
                .test_text(row.name.clone()),
        )
        .child(mark(session, line.sign, look.selected, PLACE))
        .children(
            look.in_a_pair
                .then(|| inline_icon(IconName::Columns2).text_color(theme.muted_foreground)),
        )
        .children(age)
        .when(look.near, |title| {
            title.child(div().flex_none().w(size::KEY))
        });
    let second = line.text.as_ref();
    let second = second.map(|_| second_line(row, look, window, cx));
    v_flex()
        .id(ids::session_words(PLACE, session.id))
        .w_full()
        .type_meta()
        .child(title)
        .children(second)
}

impl Sidebar {
    pub(super) fn late_row(
        &self,
        row: &Row,
        plate: Plated,
        now: DateTime<Utc>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let here = self.walk.is_here(Spot::Session(row.session.id));
        let (sidebar, row) = (cx.entity(), row.clone());
        lazy(row.height(), here, move |window, cx| {
            sidebar.update(cx, |sidebar, cx| {
                sidebar.session_row(&row, plate, now, window, cx)
            })
        })
        .into_any_element()
    }

    fn point_at(&mut self, id: SessionId, on: bool, cx: &mut Context<Self>) {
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
        shown: &Row,
        plate: Plated,
        now: DateTime<Utc>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (session, line) = (&shown.session, &shown.line);
        let id = session.id;
        let selected = plate.is_selected();
        let spot = Spot::Session(id);
        let near = self.walk.is_here(spot) && self.is_walked_by_keys(window, cx);
        let sidebar = cx.entity();
        let pointed = move |on: bool, cx: &mut App| {
            sidebar.update(cx, |view, cx| view.point_at(id, on, cx));
        };
        let row = chrome_row(ids::sidebar_session(id), selected, pointed, window, cx);
        if near {
            self.pointed = Some(id);
        }
        let plates = Plates::of_chrome(cx).beneath(cx);
        let under = match selected {
            true => plates.chosen,
            false => plates.hover,
        };
        let grounds = (under, plates.pressed);
        let more = (self.pointed == Some(id)).then(|| self.more(id, near, grounds));
        let told = Told::when_asked(id, shown.name.clone(), &self.cockpit);
        let cockpit = self.cockpit.read(cx);
        let look = Look {
            selected,
            near: near || self.over == Some(id),
            in_a_pair: cockpit.beside_shown().is_some() && cockpit.has_a_column(id),
        };
        let words = words(shown, look, now, window, cx).tooltip(told);
        let menu = session_menu::menu(&self.cockpit, id);
        let carried = CarriedSession {
            id,
            name: shown.name.clone(),
        };
        self.walkable(row, spot, spoken(session, line), cx)
            .on_drag(carried, {
                let list = self.cockpit.clone();
                move |carried, at, window, cx| {
                    list.update(cx, |cockpit, cx| cockpit.close_projects(cx));
                    carried.shadow(at, window, cx)
                }
            })
            .group(ROW_GROUP)
            .when(plate == Plated::Beneath, |row| row.bg(transparent_black()))
            .h(shown.height())
            .pr(space::S2)
            .type_meta()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(words)
                    .children(more),
            )
            .test_support()
            .map(|row| self.walk.stop(spot, row))
            .context_menu(menu)
            .occlude(true)
            .into_any_element()
    }

    fn more(&self, id: SessionId, near: bool, (under, pressed): (Hsla, Hsla)) -> Stateful<Div> {
        session_menu::more(&self.cockpit, id, PLACE)
            .id(child(&ids::session_more(PLACE, id), "plate"))
            .absolute()
            .top_0()
            .right_0()
            .h(size::META_LINE)
            .items_center()
            .pl(space::S1)
            .bg(under)
            .group_active(ROW_GROUP, move |more| more.bg(pressed))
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
