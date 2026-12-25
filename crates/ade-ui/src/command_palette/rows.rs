use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    Checkpoint, EarlierTitle, Project, ProjectId, SessionId, Spoken, TaskSession, time,
};
use ade_services::Server;
use ade_words::{self as say, Tongue};
use gpui_kit::assets::IconName;
use gpui_kit::{Action, App, SharedString};

use super::face::Face;
use super::rank::{Hit, Sought, ranked};
use crate::closed::Part;
use crate::cockpit::{Cockpit, HomeKey, SpokenPlace, hour, sidebar_groups};
use crate::decisions;
use crate::format::{age, home_path};
use crate::marks::SHELL_ICON;
use crate::panel::new_tab::told_of;
use crate::shortcuts;
use crate::signal;

const AT_REST: usize = 3;
const SSH: &str = "ssh";
const MOST_DECISIONS: usize = 5;

type Act = fn() -> Box<dyn Action>;
type Said = fn() -> &'static str;

pub enum Target {
    Run(Act),
    Step(Act, SessionId),
    Session(SessionId),
    Project(ProjectId),
    Place(SpokenPlace),
    Server(String),
    Services,
    Connections,
    Decision(ProjectId, PathBuf),
    More,
    Back(SessionId, Rc<Checkpoint>),
}

pub struct Row {
    pub label: SharedString,
    pub keywords: Vec<SharedString>,
    pub target: Target,
    pub(super) face: Face,
    other_names: Vec<SharedString>,
    at_rest: AtRest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AtRest {
    Always,
    IfThereIsRoom,
    Never,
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
    let line = Rc::new(signal::of(&session, cockpit, time::now()));
    let at_rest = match line.sign {
        _ if cockpit.shown_session() == Some(session.id) => AtRest::Never,
        sign if sign.needs_me() => AtRest::Always,
        _ => AtRest::IfThereIsRoom,
    };
    Row {
        label: SharedString::from(session.shown_title().to_owned()),
        keywords: project.iter().cloned().collect(),
        target: Target::Session(session.id),
        face: Face::Session {
            session,
            line,
            project,
        },
        other_names: Vec::new(),
        at_rest,
    }
}

fn session_rows(cockpit: &Cockpit) -> Vec<Rc<Row>> {
    let mut sessions: Vec<Arc<TaskSession>> = sidebar_groups(cockpit.state(), cockpit.pinned())
        .into_iter()
        .flat_map(|group| group.sessions)
        .map(Arc::clone)
        .collect();
    let state = cockpit.state();
    sessions.sort_by_key(|session| state.section_of(session) != HomeKey::NeedsYou);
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
            other_names: Vec::new(),
            at_rest: AtRest::Never,
        })
    };
    titles.into_iter().map(row).collect()
}

fn found_in_a_talk(label: String, target: Target, face: Face) -> Row {
    Row {
        label: label.into(),
        keywords: Vec::new(),
        target,
        face,
        other_names: Vec::new(),
        at_rest: AtRest::Never,
    }
}

pub(super) fn spoken_row(cockpit: &Cockpit, spoken: Spoken) -> Row {
    let place = SpokenPlace {
        session: spoken.session,
        event: spoken.event,
        at: spoken.at,
    };
    let age = age(spoken.at, time::now());
    let archived = spoken.archived.then(say::commands::in_the_archive);
    let parts = [
        Some(spoken.title.as_str()),
        archived,
        Some(age.as_str()),
        Some(spoken.excerpt.text.as_str()),
    ];
    let label: Vec<&str> = parts.into_iter().flatten().collect();
    let label = label.join(", ");
    let face = Face::Spoken {
        agent: spoken.agent,
        project: project_of(cockpit, spoken.project),
        title: spoken.title.into(),
        age: age.into(),
        archived,
        excerpt: Rc::new(spoken.excerpt),
    };
    found_in_a_talk(label, Target::Place(place), face)
}

pub(super) fn more_row() -> Row {
    let label = say::commands::show_more().to_owned();
    found_in_a_talk(label, Target::More, Face::More)
}

pub(super) fn decided(cockpit: &Cockpit, typed: &str) -> Option<Section> {
    if !decisions::can_be_kept() {
        return None;
    }
    let found = cockpit
        .decisions()
        .iter()
        .filter(|kept| kept.decision.is_about(typed))
        .take(MOST_DECISIONS)
        .map(|kept| {
            let label = kept.decision.title.clone();
            let target = Target::Decision(kept.project, kept.decision.file.clone());
            let face = Face::Decision {
                project: project_of(cockpit, Some(kept.project)),
                date: decisions::day_of(&kept.decision.date).into(),
            };
            Rc::new(found_in_a_talk(label, target, face))
        });
    let rows: Vec<Rc<Row>> = found.collect();
    (!rows.is_empty()).then(|| Section {
        title: say::knowledge::decisions(),
        rows,
    })
}

fn project_row(project: &Project, has_a_namesake: bool) -> Row {
    let folder = project.root.parent().unwrap_or(Path::new("/"));
    let also = say::commands::project_also().split(' ');
    Row {
        label: SharedString::from(project.name.clone()),
        keywords: also.map(SharedString::from).collect(),
        target: Target::Project(project.id),
        face: Face::Project {
            stack: project.stack.clone(),
            folder: has_a_namesake.then(|| home_path(folder).into()),
        },
        other_names: Vec::new(),
        at_rest: AtRest::IfThereIsRoom,
    }
}

fn server_row(server: &Server) -> Row {
    let place = SharedString::from(told_of(server));
    Row {
        label: say::servers::terminal_on(&server.name).into(),
        keywords: vec![SSH.into(), place.clone()],
        target: Target::Server(server.name.clone()),
        face: Face::Here {
            icon: SHELL_ICON,
            place: Some(place),
        },
        other_names: vec![server.name.clone().into()],
        at_rest: AtRest::Never,
    }
}

fn page_row(name: Said, icon: IconName, also: &[&'static str], target: Target) -> Row {
    let names = Tongue::ALL.map(|tongue| SharedString::from(say::said_in(tongue, name)));
    Row {
        label: name().into(),
        keywords: also.iter().map(|word| SharedString::from(*word)).collect(),
        target,
        face: Face::Here { icon, place: None },
        other_names: names.into_iter().collect(),
        at_rest: AtRest::Never,
    }
}

fn page_rows(cockpit: &Cockpit) -> Vec<Row> {
    if !Part::Links.is_open() {
        return Vec::new();
    }
    let shown = cockpit
        .shown_session()
        .and_then(|_| cockpit.selected_session());
    let services = shown.filter(|session| cockpit.has_services(session));
    let services = services.map(|_| {
        let also = ["docker", "compose", "containers"];
        let name = say::services::services;
        page_row(name, IconName::Database, &also, Target::Services)
    });
    let also = [
        "mcp", "linear", "jira", "sentry", "figma", "github", "gitlab",
    ];
    let name = say::connections::connections;
    let connections = page_row(name, IconName::Plug, &also, Target::Connections);
    services.into_iter().chain([connections]).collect()
}

fn server_rows(cockpit: &Cockpit) -> Vec<Rc<Row>> {
    if cockpit.shown_session().is_none() {
        return Vec::new();
    }
    let servers = cockpit.servers_known().servers.iter();
    servers.map(|server| Rc::new(server_row(server))).collect()
}

fn command_row(command: shortcuts::Command, of: Option<SessionId>) -> Row {
    let also = command.keywords().into_iter();
    let names = command.other_names().into_iter();
    Row {
        label: command.label.into(),
        keywords: also.map(SharedString::from).collect(),
        target: match of {
            Some(session) => Target::Step(command.action, session),
            None => Target::Run(command.action),
        },
        face: Face::Command {
            icon: command.icon,
            aside: command.aside.map(SharedString::from),
            action: command.action,
        },
        other_names: names.map(SharedString::from).collect(),
        at_rest: AtRest::Always,
    }
}

fn back_rows(cockpit: &Cockpit) -> Vec<Row> {
    let Some(session) = cockpit.shown_session() else {
        return Vec::new();
    };
    let messages = cockpit.messages_to_go_back_to(session).into_iter();
    let rows = messages.map(|(point, said)| {
        let also = say::back::command_also().split(' ');
        Row {
            label: say::back::command_label(hour(point.taken_at)).into(),
            keywords: also.map(SharedString::from).collect(),
            target: Target::Back(session, Rc::new(point)),
            face: Face::Message { said: said.into() },
            other_names: Vec::new(),
            at_rest: AtRest::Never,
        }
    });
    rows.collect()
}

pub fn sections(cockpit: &Cockpit, cx: &App) -> Vec<Section> {
    let projects = cockpit.state().projects();
    let has_a_namesake = |project: &Project| {
        let alike = projects.iter().filter(|other| other.name == project.name);
        alike.count() > 1
    };
    let shown = cockpit.shown_session();
    let steps = shortcuts::steps(cockpit, cx).into_iter();
    let steps = steps.map(|step| command_row(step, shown));
    let session = shown.and_then(|id| cockpit.state().session(id));
    let commands = shortcuts::commands_for(session.map(|it| &**it)).into_iter();
    let commands = steps.chain(commands.map(|command| command_row(command, None)));
    let commands = commands.chain(page_rows(cockpit));
    let commands = commands.chain(back_rows(cockpit));
    [
        (say::commands::sessions(), session_rows(cockpit)),
        (
            say::commands::projects(),
            projects
                .iter()
                .map(|project| Rc::new(project_row(project, has_a_namesake(project))))
                .collect(),
        ),
        (say::servers::servers(), server_rows(cockpit)),
        (say::commands::commands(), commands.map(Rc::new).collect()),
    ]
    .into_iter()
    .filter(|(_, rows)| !rows.is_empty())
    .map(|(title, rows)| Section { title, rows })
    .collect()
}

impl Row {
    pub fn aside(&self) -> Option<&SharedString> {
        match &self.face {
            Face::Project { folder, .. } => folder.as_ref(),
            Face::Command { aside, .. } => aside.as_ref(),
            Face::Message { said } => Some(said),
            Face::Session { project, .. }
            | Face::Earlier { project, .. }
            | Face::Spoken { project, .. }
            | Face::Decision { project, .. } => project.as_ref(),
            Face::Here { place, .. } => place.as_ref(),
            Face::More => None,
        }
    }

    fn hit(&self, sought: &Sought) -> Option<Hit> {
        let names = std::iter::once(&self.label).chain(&self.other_names);
        sought.hit(names, &self.keywords)
    }
}

fn at_rest(sections: &[Section]) -> Vec<Section> {
    let sections = sections.iter().map(|section| {
        let mut room = AT_REST;
        let rows = section.rows.iter().filter(|row| match row.at_rest {
            AtRest::Always => true,
            AtRest::Never => false,
            AtRest::IfThereIsRoom => {
                let fits = room > 0;
                room = room.saturating_sub(1);
                fits
            }
        });
        Section {
            title: section.title,
            rows: rows.cloned().collect(),
        }
    });
    sections
        .filter(|section| !section.rows.is_empty())
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Earlier {
    Ranked,
    Last,
}

pub fn found(
    sections: &[Section],
    earlier: (&[Rc<Row>], Earlier),
    sought: &Sought,
) -> Vec<Section> {
    if sought.is_empty() {
        return at_rest(sections);
    }
    let found = found_as_typed(sections, earlier, sought);
    match found.is_empty() {
        true => found_as_typed(sections, earlier, &sought.on_the_other_keyboard()),
        false => found,
    }
}

fn found_as_typed(
    sections: &[Section],
    earlier: (&[Rc<Row>], Earlier),
    sought: &Sought,
) -> Vec<Section> {
    let among = |rows: &[Rc<Row>], title| {
        let (best, rows) = ranked(rows, |row| row.hit(sought));
        let rows = rows.into_iter().cloned().collect();
        best.map(|best| (best, Section { title, rows }))
    };
    let (earlier, stands) = earlier;
    let earlier = among(earlier, say::commands::earlier());
    let (inside, last) = match stands {
        Earlier::Ranked => (earlier, None),
        Earlier::Last => (None, earlier),
    };
    let mut found: Vec<(Hit, Section)> = sections
        .iter()
        .filter_map(|section| among(&section.rows, section.title))
        .chain(inside)
        .collect();
    found.sort_by_key(|(best, _)| *best);
    let found = found.into_iter().chain(last);
    found.map(|(_, section)| section).collect()
}
