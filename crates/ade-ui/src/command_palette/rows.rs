use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{EarlierTitle, Project, ProjectId, SessionId, TaskSession, time};
use ade_words as say;
use gpui_kit::{Action, App, SharedString};

use super::face::Face;
use super::rank::{Hit, Sought, ranked};
use crate::cockpit::{Cockpit, sidebar_groups};
use crate::format::{age, home_path};
use crate::shortcuts;
use crate::signal::Flag;

pub enum Target {
    Run(fn() -> Box<dyn Action>),
    Session(SessionId),
    Project(ProjectId),
}

pub struct Row {
    pub label: SharedString,
    pub keywords: Vec<SharedString>,
    pub target: Target,
    pub(super) face: Face,
    other_name: Option<SharedString>,
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub rows: Vec<Rc<Row>>,
}

fn project_of(cockpit: &Cockpit, project: Option<ProjectId>) -> Option<SharedString> {
    let project = cockpit.state().project(project?)?;
    Some(SharedString::from(project.name.clone()))
}

fn session_row(cockpit: &Cockpit, session: Arc<TaskSession>) -> Row {
    let project = project_of(cockpit, session.project_id);
    Row {
        label: SharedString::from(session.title.clone()),
        keywords: project.iter().cloned().collect(),
        target: Target::Session(session.id),
        face: Face::Session { session, project },
        other_name: None,
    }
}

fn session_rows(cockpit: &Cockpit) -> Vec<Rc<Row>> {
    let mut sessions: Vec<Arc<TaskSession>> = sidebar_groups(cockpit.state(), cockpit.pinned())
        .into_iter()
        .flat_map(|group| group.sessions)
        .map(Arc::clone)
        .collect();
    sessions.sort_by_key(|session| Flag::of(session) != Some(Flag::NeedsYou));
    let rows = sessions.into_iter();
    rows.map(|session| Rc::new(session_row(cockpit, session)))
        .collect()
}

pub(super) fn earlier_rows(cockpit: &Cockpit, titles: Vec<EarlierTitle>) -> Vec<Rc<Row>> {
    let now = time::now();
    let row = |earlier: EarlierTitle| {
        let project = project_of(cockpit, earlier.project);
        Rc::new(Row {
            label: earlier.title.into(),
            keywords: project.iter().cloned().collect(),
            target: Target::Session(earlier.id),
            face: Face::Earlier {
                agent: earlier.agent,
                project,
                age: age(earlier.updated_at, now).into(),
            },
            other_name: None,
        })
    };
    titles.into_iter().map(row).collect()
}

fn project_row(project: &Project) -> Row {
    let folder = project.root.parent().unwrap_or(Path::new("/"));
    let also = say::commands::project_also().split(' ');
    Row {
        label: SharedString::from(project.name.clone()),
        keywords: also.map(SharedString::from).collect(),
        target: Target::Project(project.id),
        face: Face::Project {
            stack: project.stack.clone(),
            folder: home_path(folder).into(),
        },
        other_name: None,
    }
}

fn command_row(command: shortcuts::Command) -> Row {
    let also = command.keywords().into_iter();
    Row {
        label: command.label.into(),
        keywords: also.map(SharedString::from).collect(),
        target: Target::Run(command.action),
        face: Face::Command {
            icon: command.icon,
            action: command.action,
        },
        other_name: command.in_english().map(SharedString::from),
    }
}

pub fn sections(cockpit: &Cockpit, cx: &App) -> Vec<Section> {
    let projects = cockpit.state().projects().iter();
    let steps = shortcuts::steps(cockpit, cx).into_iter();
    let commands = steps.chain(shortcuts::commands()).map(command_row);
    [
        (say::commands::sessions(), session_rows(cockpit)),
        (
            say::commands::projects(),
            projects
                .map(|project| Rc::new(project_row(project)))
                .collect(),
        ),
        (say::commands::commands(), commands.map(Rc::new).collect()),
    ]
    .into_iter()
    .filter(|(_, rows)| !rows.is_empty())
    .map(|(title, rows)| Section { title, rows })
    .collect()
}

impl Row {
    fn hit(&self, sought: &Sought) -> Option<Hit> {
        let names = std::iter::once(&self.label).chain(&self.other_name);
        sought.hit(names, &self.keywords)
    }
}

pub fn found(sections: &[Section], earlier: &[Rc<Row>], sought: &Sought) -> Vec<Section> {
    if sought.is_empty() {
        return sections.to_vec();
    }
    let among = |rows: &[Rc<Row>], title| {
        let (best, rows) = ranked(rows, |row| row.hit(sought));
        let rows = rows.into_iter().cloned().collect();
        best.map(|best| (best, Section { title, rows }))
    };
    let mut found: Vec<(Hit, Section)> = sections
        .iter()
        .filter_map(|section| among(&section.rows, section.title))
        .collect();
    found.sort_by_key(|(best, _)| *best);
    found
        .into_iter()
        .chain(among(earlier, say::commands::earlier()))
        .map(|(_, section)| section)
        .collect()
}
