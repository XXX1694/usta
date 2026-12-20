mod rows;

use std::sync::Arc;

use ade_core::{Project, TaskSession, time};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, SharedString, TestSupportExt, Window, div};

use self::rows::{card, project_row};
use crate::cockpit::{Cockpit, HomeKey, home_sections};
use crate::format::counted;
use crate::theme::layout;
use crate::tokens::{Type, space};
use crate::widgets::{lit_primary, section_label};
use crate::{ids, new_session, projects};

pub fn home(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    let now = time::now();
    let view = cockpit.read(cx);
    let state = view.state();
    let pending_only = view.pending_only();
    let summary = format!(
        "{} · {} in {}",
        match state.pending().len() {
            0 => "Nothing is waiting for you".to_owned(),
            count => format!("{count} waiting for you"),
        },
        counted(state.active_sessions().count(), "session"),
        counted(state.projects().len(), "project"),
    );
    let sections: Vec<(HomeKey, Vec<Placed>)> = home_sections(state, pending_only)
        .into_iter()
        .map(|section| {
            let placed = section
                .sessions
                .into_iter()
                .map(|session| (session.clone(), state.project_of(session).cloned()))
                .collect();
            (section.key, placed)
        })
        .collect();
    let quiet: Vec<(Arc<Project>, Option<Arc<TaskSession>>)> = state
        .quiet_projects()
        .into_iter()
        .map(|(project, last)| (project.clone(), last.cloned()))
        .collect();
    let groups: Vec<AnyElement> = sections
        .into_iter()
        .map(|(key, placed)| {
            let cards: Vec<AnyElement> = placed
                .iter()
                .map(|(session, project)| card(cockpit, session, project.as_ref(), now, window, cx))
                .collect();
            group(ids::home_section(key), key.title(), cards, cx)
        })
        .collect();
    let rows: Vec<AnyElement> = quiet
        .iter()
        .map(|(project, last)| project_row(cockpit, project, last.as_ref(), now, cx))
        .collect();
    let body = v_flex()
        .w_full()
        .max_w(layout::INBOX_WIDTH)
        .mx_auto()
        .px(space::S8)
        .pt(space::S8)
        .pb(space::S12)
        .gap(space::S6)
        .child(header(cockpit, summary, pending_only, cx))
        .child(if groups.is_empty() {
            empty(cockpit, pending_only, cx).into_any_element()
        } else {
            v_flex().gap(space::S8).children(groups).into_any_element()
        })
        .when(!rows.is_empty(), |body| {
            body.child(group(ids::HOME_PROJECTS, "Projects", rows, cx))
        });
    div()
        .id(ids::HOME_SCROLL)
        .size_full()
        .child(body)
        .overflow_y_scrollbar()
        .into_any_element()
}

type Placed = (Arc<TaskSession>, Option<Arc<Project>>);

fn group(
    id: impl Into<gpui_kit::ElementId>,
    title: &'static str,
    children: Vec<AnyElement>,
    cx: &App,
) -> AnyElement {
    v_flex()
        .id(id)
        .w_full()
        .gap(space::S2)
        .child(section_label(title, cx).px(space::S1))
        .children(children)
        .test_support()
        .into_any_element()
}

fn header(cockpit: &Entity<Cockpit>, summary: String, pending_only: bool, cx: &App) -> Div {
    let toggle = cockpit.clone();
    let launcher = cockpit.clone();
    h_flex()
        .items_end()
        .justify_between()
        .gap(space::S4)
        .child(
            v_flex()
                .min_w_0()
                .gap(space::S1)
                .child(div().type_heading().font_semibold().child("Home"))
                .child(
                    div()
                        .type_meta()
                        .text_color(cx.theme().muted_foreground)
                        .child(SharedString::from(summary)),
                ),
        )
        .child(
            h_flex()
                .flex_none()
                .gap(space::S4)
                .child(
                    Switch::new(ids::HOME_PENDING)
                        .small()
                        .label("Pending")
                        .checked(pending_only)
                        .on_click(move |checked, _, cx| {
                            toggle.update(cx, |cockpit, cx| {
                                cockpit.set_pending_only(*checked, cx);
                            });
                        }),
                )
                .child(lit_primary(
                    Button::new(ids::HOME_NEW_SESSION)
                        .primary()
                        .small()
                        .label("New session")
                        .on_click(move |_, window, cx| {
                            new_session::open(&launcher, None, window, cx);
                        }),
                    true,
                    cx,
                )),
        )
}

fn empty(cockpit: &Entity<Cockpit>, pending_only: bool, cx: &App) -> Div {
    let show_all = cockpit.clone();
    let start = cockpit.clone();
    let has_projects = !cockpit.read(cx).state().projects().is_empty();
    let sentence = match (pending_only, has_projects) {
        (true, _) => "Nothing is waiting for you.",
        (false, true) => "No sessions are running.",
        (false, false) => "Add a project folder to start a session in it.",
    };
    v_flex()
        .items_center()
        .gap(space::S3)
        .py(space::S12)
        .text_color(cx.theme().muted_foreground)
        .child(sentence)
        .child(if pending_only {
            Button::new(ids::HOME_SHOW_ALL)
                .ghost()
                .small()
                .label("Show all sessions")
                .on_click(move |_, _, cx| {
                    show_all.update(cx, |cockpit, cx| cockpit.set_pending_only(false, cx));
                })
        } else if has_projects {
            Button::new(ids::HOME_START)
                .ghost()
                .small()
                .label("New session")
                .on_click(move |_, window, cx| new_session::open(&start, None, window, cx))
        } else {
            Button::new(ids::HOME_START)
                .ghost()
                .small()
                .label("Add project")
                .on_click(move |_, window, cx| {
                    projects::pick(&start, window, cx, |_, _, _| {});
                })
        })
}
