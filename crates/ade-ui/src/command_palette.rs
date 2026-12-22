use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentKind, AgentStatus, Project, ProjectId, SessionId, TaskSession, time};
use gpui_kit::assets::IconName;
use gpui_kit::base::IndexPath;
use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::{ActiveTheme, Sizable, WindowExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Action, App, Div, Entity, SharedString, TestSupportExt, Window, div};

use crate::brands::stack_mark;
use crate::cockpit::{Cockpit, sidebar_groups};
use crate::format::{age, home_path};
use crate::ids;
use crate::key_caps::key_caps;
use crate::shortcuts;
use crate::signal::{self, Flag};
use crate::status::status_label;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space, width};
use crate::widgets::{agent_mark, row_icon};

const PLACE: &str = "palette";
const EARLIER: &str = "Earlier";

pub enum Target {
    Run(fn() -> Box<dyn Action>),
    Session(SessionId),
    Project(ProjectId),
}

#[derive(Clone)]
enum Face {
    Session {
        session: Arc<TaskSession>,
        project: Option<SharedString>,
    },
    Earlier {
        id: SessionId,
        agent: AgentKind,
        project: Option<SharedString>,
        age: SharedString,
    },
    Project {
        stack: Option<String>,
        folder: SharedString,
    },
    Command {
        icon: IconName,
        action: fn() -> Box<dyn Action>,
    },
}

pub struct Row {
    pub label: SharedString,
    pub keywords: Vec<SharedString>,
    pub target: Target,
    face: Face,
}

pub struct Section {
    pub title: &'static str,
    pub rows: Vec<Row>,
}

fn session_rows(cockpit: &Cockpit) -> Vec<Row> {
    let state = cockpit.state();
    let mut sessions: Vec<Arc<TaskSession>> = sidebar_groups(state, cockpit.pinned(), "")
        .into_iter()
        .flat_map(|group| group.sessions)
        .map(Arc::clone)
        .collect();
    sessions.sort_by_key(|session| Flag::of(session) != Some(Flag::NeedsYou));
    sessions
        .into_iter()
        .map(|session| {
            let project = session
                .project_id
                .and_then(|id| state.project(id))
                .map(|project| SharedString::from(project.name.clone()));
            Row {
                label: SharedString::from(session.title.clone()),
                keywords: project.iter().cloned().collect(),
                target: Target::Session(session.id),
                face: Face::Session { session, project },
            }
        })
        .collect()
}

fn project_row(project: &Project) -> Row {
    let folder = project.root.parent().unwrap_or(Path::new("/"));
    Row {
        label: SharedString::from(project.name.clone()),
        keywords: ["project", "run", "checks", "worktrees"]
            .map(SharedString::from)
            .to_vec(),
        target: Target::Project(project.id),
        face: Face::Project {
            stack: project.stack.clone(),
            folder: home_path(folder).into(),
        },
    }
}

fn command_row(command: shortcuts::Command) -> Row {
    Row {
        label: command.label.into(),
        keywords: command
            .keywords
            .iter()
            .map(|word| SharedString::from(*word))
            .collect(),
        target: Target::Run(command.action),
        face: Face::Command {
            icon: command.icon,
            action: command.action,
        },
    }
}

pub fn sections(cockpit: &Cockpit) -> Vec<Section> {
    let projects = cockpit.state().projects().iter();
    let commands = shortcuts::commands().into_iter();
    [
        ("Sessions", session_rows(cockpit)),
        (
            "Projects",
            projects.map(|project| project_row(project)).collect(),
        ),
        ("Commands", commands.map(command_row).collect()),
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
    window.open_dialog(cx, move |dialog, _, cx| {
        let chosen = sections.clone();
        let cockpit = cockpit.clone();
        let (past, typed) = (earlier.clone(), searching.clone());
        let list = Command::new(&state)
            .placeholder("Go to a session, a project or a command")
            .bordered(false)
            .large()
            .rounded(radius::LG - layout::HAIRLINE)
            .bg(cx.theme().popover)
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
            .rounded(radius::LG)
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
                        Row {
                            label: earlier.title.into(),
                            keywords: project.iter().cloned().collect(),
                            target: Target::Session(earlier.id),
                            face: Face::Earlier {
                                id: earlier.id,
                                agent: earlier.agent,
                                project,
                                age: age(earlier.updated_at, now).into(),
                            },
                        }
                    })
                    .collect();
                window.refresh();
            })
        })
        .detach();
}

fn item(row: &Row) -> CommandItem {
    let (label, face) = (row.label.clone(), row.face.clone());
    let item = CommandItem::new()
        .label(row.label.clone())
        .keywords(row.keywords.iter().cloned())
        .child(move |window, cx| face.row(&label, window, cx));
    match &row.target {
        Target::Run(action) => item.action(action()),
        Target::Session(_) | Target::Project(_) => item,
    }
}

fn state_of(session: &TaskSession, cx: &App) -> Div {
    let flag = Flag::of(session);
    let word = flag.map_or_else(|| status_label(session.agent_status), Flag::word);
    let tone = flag.map_or(cx.theme().muted_foreground, |flag| flag.color(cx));
    div()
        .flex_none()
        .w(width::LANE_STATE)
        .text_right()
        .text_color(tone)
        .child(word)
}

impl Face {
    fn row(&self, label: &SharedString, window: &Window, cx: &App) -> Div {
        let quiet = cx.theme().muted_foreground;
        let aside = |text: SharedString| {
            div()
                .flex_none()
                .max_w(width::NAME)
                .truncate()
                .text_color(quiet)
                .child(text)
        };
        let (mark, end) = match self {
            Face::Session { session, project } => (
                signal::mark(session, true, false, PLACE, cx),
                h_flex()
                    .children(project.clone().map(aside))
                    .child(state_of(session, cx)),
            ),
            Face::Earlier {
                id,
                agent,
                project,
                age,
            } => (
                agent_mark(
                    *agent,
                    AgentStatus::Done,
                    false,
                    ids::palette_earlier(*id),
                    cx,
                ),
                h_flex().children(project.clone().map(aside)).child(
                    div()
                        .flex_none()
                        .w(width::LANE_STATE)
                        .text_right()
                        .text_color(quiet)
                        .child(age.clone()),
                ),
            ),
            Face::Project { stack, folder } => (
                stack_mark(stack.as_deref(), size::ICON, cx),
                h_flex().child(aside(folder.clone())),
            ),
            Face::Command { icon, action } => (
                row_icon(*icon).text_color(quiet).into_any_element(),
                h_flex().children(key_caps(action().as_ref(), window, cx)),
            ),
        };
        h_flex()
            .flex_1()
            .min_w_0()
            .h(size::TITLE_LINE)
            .gap(space::S3)
            .child(mark)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .child(label.clone()),
            )
            .child(end.flex_none().type_meta())
    }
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
