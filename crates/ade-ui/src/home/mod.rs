mod fold;
mod keys;
mod quiet;
mod rows;
mod welcome;

use std::sync::Arc;

use ade_core::{Project, ProjectId, TaskSession, time};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Stateful, TestSupportExt, Window, div};

use self::keys::{Keys, Spot};
use self::rows::session_row;
use crate::cockpit::{Cockpit, HomeKey, home_sections};
use crate::fill;
use crate::format::counted;
use crate::segmented::{Segment, segmented};
use crate::surface::grouped;
use crate::theme::layout;
use crate::tokens::space;
use crate::{ids, new_session, page};

const ALL: &str = "All";
const WAITING: &str = "Waiting";
const WAITING_AT: usize = 1;
const NOTHING_WAITS: &str = "Nothing is waiting for you";
const SHOW_ALL: &str = "Show all sessions";

struct Entry {
    session: Arc<TaskSession>,
    project: Option<Arc<Project>>,
    section: HomeKey,
}

pub fn home(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> AnyElement {
    if cockpit.read(cx).state().projects().is_empty()
        && cockpit.read(cx).state().active_sessions().next().is_none()
    {
        return welcome::welcome(cockpit, cx);
    }
    let now = time::now();
    let roomy = center_width(cockpit, cx) >= layout::INBOX_ROOMY;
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
            let rows: Vec<Stateful<Div>> = entries
                .iter()
                .map(|entry| session_row(cockpit, entry, &keys, roomy, now, window, cx))
                .collect();
            let waiting = key == HomeKey::NeedsYou;
            group(ids::home_section(key), key.title(), rows, waiting, cx)
        })
        .collect();
    let nothing = groups.is_empty() && pending_only;
    let projects = (!pending_only)
        .then(|| quiet::rows(cockpit, &keys, now, window, cx))
        .filter(|rows| !rows.is_empty());
    let body = page::column()
        .child(header(cockpit, pending_only, cx))
        .when(nothing, |body| body.child(nothing_waits(cockpit, cx)))
        .children(groups)
        .children(projects.map(|rows| group(ids::HOME_PROJECTS, "Projects", rows, false, cx)));
    let scroll = keys.scroll(cx);
    div()
        .size_full()
        .on_key_down(move |event, window, cx| keys.walked(event, window, cx))
        .child(page::scrolled(ids::HOME_SCROLL, &scroll, body))
        .into_any_element()
}

fn center_width(cockpit: &Entity<Cockpit>, cx: &App) -> gpui_kit::Pixels {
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

fn group(
    id: impl Into<gpui_kit::ElementId>,
    title: &'static str,
    rows: Vec<Stateful<Div>>,
    waiting: bool,
    cx: &App,
) -> AnyElement {
    v_flex()
        .id(id)
        .w_full()
        .gap(space::S2)
        .child(page::section(title, Some(rows.len()), cx))
        .child(grouped(rows, waiting, cx))
        .test_support()
        .into_any_element()
}

fn headline(needing: usize, ready: usize) -> String {
    match (needing, ready) {
        (0, 0) => "Nothing needs you".to_owned(),
        (0, 1) => "1 session is ready for review".to_owned(),
        (0, many) => format!("{many} sessions are ready for review"),
        (1, _) => "1 session needs you".to_owned(),
        (many, _) => format!("{many} sessions need you"),
    }
}

fn summary(working: usize, ready: usize, projects: usize) -> String {
    let mut parts = Vec::new();
    if working > 0 {
        parts.push(format!("{working} working"));
    }
    if ready > 0 {
        parts.push(format!("{ready} ready for review"));
    }
    if parts.is_empty() {
        parts.push("No agent is working".to_owned());
    }
    parts.push(counted(projects, "project"));
    parts.join(" · ")
}

fn header(cockpit: &Entity<Cockpit>, pending_only: bool, cx: &App) -> Div {
    let state = cockpit.read(cx).state();
    let within = |key: HomeKey| {
        state
            .active_sessions()
            .filter(|session| HomeKey::of(session.agent_status) == key)
            .count()
    };
    let (needing, ready) = (state.needs_you_count(), within(HomeKey::Review));
    let summary = summary(
        within(HomeKey::Working),
        if needing > 0 { ready } else { 0 },
        state.projects().len(),
    );
    let pending = state.pending().len();
    let filter = cockpit.clone();
    let launcher = cockpit.clone();
    h_flex()
        .items_start()
        .gap(space::S4)
        .child(page::title(
            headline(needing, ready),
            Some(page::subtitle(summary, cx)),
        ))
        .child(
            h_flex()
                .flex_none()
                .gap(space::S3)
                .child(segmented(
                    ids::HOME_PENDING,
                    [
                        Segment::new(ALL),
                        Segment::new(WAITING).counted(pending, fill::waiting(cx)),
                    ],
                    if pending_only { WAITING_AT } else { 0 },
                    move |at: &usize, _, cx| {
                        let only = *at == WAITING_AT;
                        filter.update(cx, |cockpit, cx| cockpit.set_pending_only(only, cx));
                    },
                    cx,
                ))
                .child(
                    Button::new(ids::HOME_NEW_SESSION)
                        .primary()
                        .label("New session")
                        .on_click(move |_, window, cx| {
                            new_session::open(&launcher, None, window, cx);
                        }),
                ),
        )
}

fn nothing_waits(cockpit: &Entity<Cockpit>, cx: &App) -> Div {
    let show_all = cockpit.clone();
    v_flex()
        .items_center()
        .gap(space::S3)
        .py(space::S12)
        .text_color(cx.theme().muted_foreground)
        .child(NOTHING_WAITS)
        .child(
            Button::new(ids::HOME_SHOW_ALL)
                .outline()
                .label(SHOW_ALL)
                .on_click(move |_, _, cx| {
                    show_all.update(cx, |cockpit, cx| cockpit.set_pending_only(false, cx));
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_headline_answers_whether_anything_needs_the_person() {
        assert_eq!(headline(0, 0), "Nothing needs you");
        assert_eq!(headline(0, 1), "1 session is ready for review");
        assert_eq!(headline(0, 2), "2 sessions are ready for review");
        assert_eq!(headline(1, 2), "1 session needs you");
        assert_eq!(headline(3, 0), "3 sessions need you");
    }

    #[test]
    fn the_summary_names_only_what_there_is() {
        assert_eq!(
            summary(3, 1, 4),
            "3 working · 1 ready for review · 4 projects"
        );
        assert_eq!(summary(0, 0, 1), "No agent is working · 1 project");
    }
}
