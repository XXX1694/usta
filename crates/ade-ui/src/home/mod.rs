mod fold;
mod keys;
pub(crate) mod leaf;
mod opening;
mod quiet;
mod rows;
pub(crate) mod welcome;

use std::sync::Arc;

use ade_core::{Project, ProjectId, TaskSession, time};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Hsla, TestSupportExt, Window, div};

use self::keys::{Keys, Spot};
use self::leaf::{Leaf, heading};
use self::rows::session_row;
use crate::cockpit::{Cockpit, HomeKey, home_sections};
use crate::fill;
use crate::tokens::{Type, leaf as paper, space};
use crate::words::Words as _;
use crate::{ids, page};

pub use crate::tokens::leaf::PAGE;

const NOTHING_WAITS: &str = "Nothing is waiting";
const SHOW_ALL: &str = "Show all";

#[derive(Clone)]
struct Entry {
    session: Arc<TaskSession>,
    project: Option<Arc<Project>>,
    section: HomeKey,
}

pub fn home(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    if cockpit.read(cx).is_reading_the_store() {
        return div().into_any_element();
    }
    if cockpit.read(cx).is_arriving() {
        return welcome::welcome(cockpit, window, cx);
    }
    let now = time::now();
    let leaf = Leaf::of(center_width(cockpit, cx));
    let pending_only = cockpit.read(cx).pending_only();
    let sections = placed(cockpit, pending_only, cx);
    let quiet: Vec<ProjectId> = if pending_only {
        Vec::new()
    } else {
        quiet::listed(cockpit, cx)
    };
    let order = sections
        .iter()
        .flat_map(|(_, entries)| entries)
        .map(|entry| Spot::Session(entry.session.id))
        .chain(quiet.into_iter().map(Spot::Project))
        .collect();
    let keys = Keys::of(order, window, cx);
    let groups: Vec<AnyElement> = sections
        .into_iter()
        .map(|(key, entries)| {
            let rows: Vec<AnyElement> = entries
                .iter()
                .enumerate()
                .map(|(at, entry)| {
                    let title = (at == 0).then(|| key.title());
                    session_row(cockpit, (entry, title), &keys, leaf, now, window, cx)
                        .into_any_element()
                })
                .collect();
            let ink = section_ink(key, cx);
            group(ids::home_section(key), key.title(), ink, rows, leaf)
        })
        .collect();
    let nothing = groups.is_empty() && pending_only;
    let projects = (!pending_only)
        .then(|| quiet::rows(cockpit, &keys, leaf, now, window, cx))
        .filter(|rows| !rows.is_empty());
    let quiet = cx.theme().muted_foreground;
    let body = leaf
        .column()
        .child(opening::opening(cockpit, pending_only, leaf, cx))
        .when(nothing, |body| body.child(nothing_waits(cockpit, leaf, cx)))
        .children(groups)
        .children(projects.map(|rows| group(ids::HOME_PROJECTS, quiet::TITLE, quiet, rows, leaf)));
    let scroll = keys.scroll(cx);
    div()
        .size_full()
        .on_key_down(move |event, window, cx| keys.walked(event, window, cx))
        .child(page::scrolled(ids::HOME_SCROLL, &scroll, body, cx))
        .into_any_element()
}

pub(crate) fn center_width(cockpit: &Entity<Cockpit>, cx: &App) -> gpui_kit::Pixels {
    let view = cockpit.read(cx);
    let widths = view.fit_widths();
    if view.sidebar_shown() {
        widths.window - widths.sidebar
    } else {
        widths.window
    }
}

fn placed(cockpit: &Entity<Cockpit>, pending_only: bool, cx: &App) -> Vec<(HomeKey, Vec<Entry>)> {
    let state = cockpit.read(cx).state();
    home_sections(state, pending_only)
        .into_iter()
        .map(|section| {
            let entries = section
                .sessions
                .into_iter()
                .map(|session| Entry {
                    session: session.clone(),
                    project: state.project_of(session).cloned(),
                    section: section.key,
                })
                .collect();
            (section.key, entries)
        })
        .collect()
}

pub(super) fn section_ink(key: HomeKey, cx: &App) -> Hsla {
    match key {
        HomeKey::NeedsYou => fill::waiting(cx),
        _ => cx.theme().muted_foreground,
    }
}

fn group(
    id: impl Into<gpui_kit::ElementId>,
    title: &'static str,
    ink: Hsla,
    rows: Vec<AnyElement>,
    leaf: Leaf,
) -> AnyElement {
    v_flex()
        .id(id)
        .w_full()
        .pt(paper::SECTION)
        .when(!leaf.annotated(), |group| group.child(heading(title, ink)))
        .children(rows)
        .test_support()
        .into_any_element()
}

fn nothing_waits(cockpit: &Entity<Cockpit>, leaf: Leaf, cx: &App) -> Div {
    let show_all = cockpit.clone();
    let body = v_flex()
        .items_start()
        .gap(space::S2)
        .type_prose()
        .text_color(cx.theme().muted_foreground)
        .child(NOTHING_WAITS)
        .child(
            Button::new(ids::HOME_SHOW_ALL)
                .label(SHOW_ALL)
                .word(cx.theme().foreground, cx)
                .ml(-space::S3)
                .on_click(move |_, _, cx| {
                    show_all.update(cx, |cockpit, cx| cockpit.set_pending_only(false, cx));
                }),
        );
    leaf.row(None, body).pt(paper::SECTION)
}
