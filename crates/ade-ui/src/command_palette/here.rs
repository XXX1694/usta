use std::rc::Rc;

use ade_services::Server;
use ade_words::{self as say, Tongue};
use gpui_kit::SharedString;
use gpui_kit::assets::IconName;

use super::face::Face;
use super::rows::{AtRest, Row, Target};
use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::marks::SHELL_ICON;
use crate::panel::new_tab::told_of;

const SSH: &str = "ssh";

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

pub(super) fn page_rows(cockpit: &Cockpit) -> Vec<Row> {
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
