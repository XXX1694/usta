use std::cell::{Cell, RefCell};
use std::rc::Rc;

use ade_core::{ProjectId, SessionId, time};
use gpui_kit::base::IndexPath;
use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, WindowExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Action, App, Entity, SharedString, TestSupportExt, Window, div};

use crate::brands::command_icon;
use crate::cockpit::{Cockpit, sidebar_groups};
use crate::format::age;
use crate::ids;
use crate::marks::agent_icon;
use crate::shortcuts;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space};

const EARLIER: &str = "Earlier";

pub enum Target {
    Run(fn() -> Box<dyn Action>),
    Session(SessionId),
    Project(ProjectId),
}

pub struct Row {
    pub label: SharedString,
    pub icon: Icon,
    pub keywords: Vec<SharedString>,
    pub target: Target,
    pub meta: Option<SharedString>,
}

pub struct Section {
    pub title: &'static str,
    pub rows: Vec<Row>,
}

pub fn sections(cockpit: &Cockpit) -> Vec<Section> {
    let state = cockpit.state();
    let mut sessions = Vec::new();
    for group in sidebar_groups(state, cockpit.pinned(), "") {
        for session in group.sessions {
            let project = session
                .project_id
                .and_then(|id| state.project(id))
                .map(|project| SharedString::from(project.name.clone()));
            sessions.push(Row {
                label: SharedString::from(session.title.clone()),
                icon: agent_icon(session.agent),
                keywords: project.into_iter().collect(),
                target: Target::Session(session.id),
                meta: None,
            });
        }
    }
    let projects = state
        .projects()
        .iter()
        .map(|project| Row {
            label: SharedString::from(project.name.clone()),
            icon: command_icon(project.stack.as_deref()),
            keywords: vec![
                "project".into(),
                "run".into(),
                "checks".into(),
                "worktrees".into(),
            ],
            target: Target::Project(project.id),
            meta: None,
        })
        .collect();
    let commands = shortcuts::commands()
        .into_iter()
        .map(|command| Row {
            label: command.label.into(),
            icon: Icon::new(command.icon),
            keywords: command
                .keywords
                .iter()
                .map(|word| SharedString::from(*word))
                .collect(),
            target: Target::Run(command.action),
            meta: None,
        })
        .collect();
    [
        ("Sessions", sessions),
        ("Projects", projects),
        ("Commands", commands),
    ]
    .into_iter()
    .filter(|(_, rows)| !rows.is_empty())
    .map(|(title, rows)| Section { title, rows })
    .collect()
}

type Found = Rc<RefCell<Vec<Row>>>;

pub fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    if window.has_active_dialog(cx) {
        return;
    }
    let sections = Rc::new(sections(cockpit.read(cx)));
    let earlier = Found::default();
    let searching = Rc::new(Cell::new(false));
    read_earlier(cockpit, earlier.clone(), window, cx);
    let state = cx.new(|cx| CommandState::new(window, cx));
    let cockpit = cockpit.clone();
    let focused = state.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        let chosen = sections.clone();
        let cockpit = cockpit.clone();
        let (past, typed) = (earlier.clone(), searching.clone());
        let list = Command::new(&state)
            .placeholder("Go to a session, a project or a command")
            .bordered(false)
            .max_h(layout::PALETTE_HEIGHT)
            .on_query(move |query, window, _| {
                if typed.replace(!query.is_empty()) == query.is_empty() {
                    window.refresh();
                }
            })
            .on_confirm(move |at: IndexPath, window, cx| {
                window.close_dialog(cx);
                let past = past.borrow();
                let target = match chosen.get(at.section) {
                    Some(section) => section.rows.get(at.row),
                    None => past.get(at.row),
                };
                go(&cockpit, target.map(|row| &row.target), cx);
            });
        let list = sections.iter().fold(list, |list, section| {
            list.group(
                CommandGroup::new()
                    .label(section.title)
                    .items(section.rows.iter().map(item)),
            )
        });
        let past = earlier.borrow();
        let list = if searching.get() && !past.is_empty() {
            list.group(
                CommandGroup::new()
                    .label(EARLIER)
                    .items(past.iter().map(item)),
            )
        } else {
            list
        };
        dialog
            .w(layout::PALETTE_WIDTH)
            .rounded(radius::XL)
            .close_button(false)
            .p_0()
            .child(div().id(ids::PALETTE).child(list).test_support())
    });
    focused.update(cx, |state, cx| state.focus(window, cx));
}

fn read_earlier(cockpit: &Entity<Cockpit>, found: Found, window: &mut Window, cx: &mut App) {
    let read = cockpit.update(cx, |cockpit, cx| cockpit.earlier_titles(cx));
    let cockpit = cockpit.downgrade();
    window
        .spawn(cx, async move |cx| {
            let titles = read.await;
            cx.update(|window, cx| {
                let Some(cockpit) = cockpit.upgrade() else {
                    return;
                };
                let state = cockpit.read(cx).state();
                let now = time::now();
                *found.borrow_mut() = titles
                    .into_iter()
                    .map(|earlier| {
                        let project = earlier
                            .project
                            .and_then(|id| state.project(id))
                            .map(|project| SharedString::from(project.name.clone()));
                        let age = age(earlier.updated_at, now);
                        let meta = project
                            .as_ref()
                            .map_or_else(|| age.clone(), |project| format!("{project} · {age}"));
                        Row {
                            label: earlier.title.into(),
                            icon: agent_icon(earlier.agent),
                            keywords: project.into_iter().collect(),
                            target: Target::Session(earlier.id),
                            meta: Some(meta.into()),
                        }
                    })
                    .collect();
                window.refresh();
            })
        })
        .detach();
}

fn item(row: &Row) -> CommandItem {
    let item = CommandItem::new()
        .label(row.label.clone())
        .icon(row.icon.clone())
        .keywords(row.keywords.iter().cloned());
    let item = match &row.meta {
        Some(meta) => with_meta(item, row, meta.clone()),
        None => item,
    };
    match &row.target {
        Target::Run(action) => item.action(action()),
        Target::Session(_) | Target::Project(_) => item,
    }
}

fn with_meta(item: CommandItem, row: &Row, meta: SharedString) -> CommandItem {
    let (label, icon) = (row.label.clone(), row.icon.clone());
    item.child(move |_, cx| {
        h_flex()
            .w_full()
            .gap(space::S2)
            .child(icon.clone().with_size(size::ICON))
            .child(div().flex_1().min_w_0().truncate().child(label.clone()))
            .child(
                div()
                    .flex_none()
                    .type_caption()
                    .text_color(cx.theme().muted_foreground)
                    .child(meta.clone()),
            )
    })
}

fn go(cockpit: &Entity<Cockpit>, target: Option<&Target>, cx: &mut App) {
    match target {
        Some(Target::Session(id)) => {
            cockpit.update(cx, |cockpit, cx| cockpit.reach_session(*id, cx));
        }
        Some(Target::Project(id)) => {
            cockpit.update(cx, |cockpit, cx| cockpit.open_project(*id, cx));
        }
        Some(Target::Run(_)) | None => {}
    }
}
