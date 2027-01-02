use std::rc::Rc;

use ade_core::{Project, SavedPrompt};
use ade_services::Server;
use ade_words::{self as say, Tongue};
use gpui_kit::assets::IconName;
use gpui_kit::{App, SharedString};
use std::path::Path;

use super::face::Face;
use super::rows::{AtRest, Kind, Row, Section, Target, found_row, project_of};
use crate::closed::Part;
use crate::cockpit::{Cockpit, hour};
use crate::decisions;
use crate::format::home_path;
use crate::marks::SHELL_ICON;
use crate::panel::new_tab::told_of;
use crate::saved;

const SSH: &str = "ssh";
const MOST_DECISIONS: usize = 5;

type Said = fn() -> &'static str;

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

pub(super) fn project_row(project: &Project, has_a_namesake: bool) -> Row {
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

fn saved_row(cockpit: &Cockpit, prompt: SavedPrompt) -> Row {
    let place = project_of(cockpit, prompt.project);
    let also = say::saved::also().split(' ');
    Row {
        label: prompt.title().to_owned().into(),
        keywords: also.map(SharedString::from).collect(),
        face: Face::Here {
            icon: IconName::Bookmark,
            place: Some(place.unwrap_or_else(|| say::saved::saved_requests().into())),
        },
        target: Target::Saved(Rc::new(prompt)),
        other_names: Vec::new(),
        at_rest: AtRest::Never,
    }
}

pub(super) fn rows_of_here(cockpit: &Cockpit, cx: &App) -> Vec<Row> {
    let saved = saved::for_a(saved::project_of(cockpit), cx).into_iter();
    let saved = saved.map(|prompt| saved_row(cockpit, prompt));
    let pages = page_rows(cockpit).into_iter();
    pages.chain(saved).collect()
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

pub(super) fn server_rows(cockpit: &Cockpit) -> Vec<Rc<Row>> {
    if cockpit.shown_session().is_none() {
        return Vec::new();
    }
    let servers = cockpit.servers_known().servers.iter();
    servers.map(|server| Rc::new(server_row(server))).collect()
}

pub(super) fn decided(cockpit: &Cockpit, typed: &str) -> Option<Section> {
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
            Rc::new(found_row(label, target, face))
        });
    let rows: Vec<Rc<Row>> = found.collect();
    (!rows.is_empty()).then(|| Section {
        kind: Kind::Decisions,
        title: say::knowledge::decisions(),
        told: None,
        rows,
    })
}

pub(super) fn back_rows(cockpit: &Cockpit) -> Vec<Rc<Row>> {
    let Some(session) = cockpit.shown_session() else {
        return Vec::new();
    };
    let messages = cockpit.messages_to_go_back_to(session).into_iter();
    let rows = messages.map(|(point, said)| {
        let also = say::back::command_also().split(' ');
        let command = SharedString::from(say::back::command_label(hour(point.taken_at)));
        let said = match said.trim().is_empty() {
            true => command.clone(),
            false => said.into(),
        };
        Rc::new(Row {
            label: said,
            keywords: also.map(SharedString::from).collect(),
            target: Target::Back(session, Rc::new(point)),
            face: Face::Message {
                said: command.clone(),
            },
            other_names: vec![command],
            at_rest: AtRest::Never,
        })
    });
    rows.collect()
}
