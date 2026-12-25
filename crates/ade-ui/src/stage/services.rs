use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{Lack, ProjectId, time};
use ade_project::LogSource;
use ade_services::{
    Act, Blueprint, Condition, Danger, Group, Holder, Line, News, Other, Page, Part, Plan, Port,
    Ready, Seen, Service, Taken,
};
use chrono::TimeDelta;
use gpui_kit::{App, Entity};

use super::phones::named_in;
use crate::cockpit::{Cockpit, PanelTab};
use crate::panel::Panel;
use crate::sources::Place;

const WHICH: &str = "USTA_STAGE_SERVICES";
const FAR: &str = "far";
const LINKED: &str = "linked";
const SERVER: &str = "harbor-web";
const SAID: &str = "jira: https://mcp.atlassian.com/v2/mcp (HTTP) - ! Needs authentication\n\
    sentry: https://mcp.sentry.dev/mcp/harbor/mobile (HTTP) - ✔ Connected\n\
    harbor-docs: https://docs.example/mcp (HTTP) - ✔ Connected\n\
    assets: https://assets.example/mcp (HTTP) - ✘ Failed to connect\n\
    weather: https://api.example/mcp - ☂ Raining\n";
const FILE: &str = "/demo/harbor_app/compose.yaml";
const LOG: [(&str, Part); 9] = [
    ("14:02:11 listening on :8080", Part::Plain),
    ("14:02:11 connecting to db", Part::Plain),
    ("14:02:12 connected, 4 migrations found", Part::Plain),
    (
        "14:02:12 ERROR relation \"splits\" does not exist",
        Part::Fault,
    ),
    ("    at Query.run (src/store/splits.ts:41:9)", Part::Trace),
    (
        "    at loadSplits (src/routes/expenses.ts:118:17)",
        Part::Trace,
    ),
    (
        "14:02:12 the last migration that ran is 0003_expenses",
        Part::Plain,
    ),
    ("14:02:12 FATAL migrations are not applied", Part::Fault),
    ("14:02:12 exit 3", Part::Plain),
];

fn service(name: &str, condition: Condition, port: Option<(u16, u16, bool)>) -> Service {
    let port = port.map(|(published, target, is_open_to_the_network)| Port {
        published,
        target,
        is_open_to_the_network,
    });
    Service {
        name: name.to_owned(),
        project: Some("harbor".to_owned()),
        copy: None,
        condition,
        ports: port.into_iter().collect(),
        print: None,
        is_made: true,
        is_on_demand: false,
    }
}

fn other(name: &str, published: u16) -> Other {
    Other {
        name: name.to_owned(),
        project: Some("ledger-api".to_owned()),
        folder: None,
        is_up: true,
        ports: vec![Port {
            published,
            target: published,
            is_open_to_the_network: false,
        }],
    }
}

fn log() -> Page {
    let line = |(number, (text, part)): (u64, (&str, Part))| Line {
        number,
        text: text.into(),
        part,
    };
    Page {
        lines: (0..).zip(LOG).map(line).collect(),
        skipped: 0,
        is_over: true,
        groups: Vec::new(),
    }
}

fn plan(name: &str, dangers: Vec<Danger>) -> Plan {
    Plan {
        name: name.to_owned(),
        print: name.to_owned(),
        ports: Vec::new(),
        needs: Vec::new(),
        dangers,
        is_on_demand: false,
    }
}

fn seen(which: &str) -> Vec<Service> {
    let storage = |condition| service("storage", condition, Some((9000, 9000, true)));
    let db = |condition| service("db", condition, Some((5433, 5432, false)));
    let api = |condition| service("api", condition, Some((8080, 80, false)));
    match which {
        "fell" => vec![
            api(Condition::Failed(3)),
            db(Condition::Healthy),
            storage(Condition::Stopped),
        ],
        "taken" => vec![
            db(Condition::Stopped),
            api(Condition::Stopped),
            storage(Condition::Stopped),
        ],
        "asks" => vec![
            db(Condition::Healthy),
            Service {
                is_made: false,
                ..service("worker", Condition::Stopped, None)
            },
        ],
        _ => vec![
            db(Condition::Healthy),
            api(Condition::Running),
            storage(Condition::Healthy),
        ],
    }
}

fn answer(which: &str) -> Option<(Act, Ready)> {
    match which {
        "taken" => {
            let holder = Holder::Service {
                name: "db".to_owned(),
                project: Some("ledger-api".to_owned()),
            };
            let taken = Ready::PortIsTaken {
                service: "db".to_owned(),
                port: 5433,
                taken: Taken::By(holder),
            };
            Some((Act::Start("db".to_owned()), taken))
        }
        "asks" => {
            let socket = Danger::ControlsDocker(PathBuf::from("/var/run/docker.sock"));
            let file = Blueprint {
                project: "harbor".to_owned(),
                are_env_files_known: true,
                print: String::new(),
                plans: vec![plan("db", Vec::new()), plan("worker", vec![socket])],
            };
            Some((Act::StartAll, Ready::Differs(file)))
        }
        _ => None,
    }
}

fn group(title: &str, count: u64, minutes: i64, example: &[&str]) -> Group {
    let last = time::now() - TimeDelta::minutes(minutes);
    Group {
        title: title.to_owned(),
        count,
        first: last - TimeDelta::minutes(40),
        last,
        example: example.iter().map(|line| (*line).into()).collect(),
    }
}

fn far(project: ProjectId, cockpit: &Entity<Cockpit>, cx: &mut App) {
    let Some(source) = LogSource::new(SERVER, "journalctl -fu harbor") else {
        return;
    };
    let page = Page {
        groups: vec![
            group(
                "payment refused: trip …, payer …",
                14,
                0,
                &[
                    "payment refused: trip 4417, payer 90211",
                    "  at charge (payments.dart:52)",
                    "  at settle (trips.dart:118)",
                ],
            ),
            group(
                "ValueError: rate is missing",
                2,
                25,
                &["ValueError: rate is missing"],
            ),
        ],
        ..log()
    };
    let place = Place {
        project,
        name: SERVER.to_owned(),
    };
    let sources = cockpit.read(cx).sources().clone();
    sources.update(cx, |sources, cx| sources.pretend(place, source, page, cx));
}

pub(super) fn set(
    project: ProjectId,
    cockpit: &Entity<Cockpit>,
    panel: &Entity<Panel>,
    cx: &mut App,
) {
    let Some(which) = named_in(WHICH) else {
        return;
    };
    if which == LINKED {
        let connections = cockpit.read(cx).connections().clone();
        connections.update(cx, |connections, cx| connections.pretend(project, SAID, cx));
        return;
    }
    let news = match which.as_str() {
        "off" => News::Lacks {
            lack: Lack::NotRunning,
            opens_its_app: true,
        },
        which => News::Seen(Arc::new(Seen {
            services: seen(which),
            others: vec![other("cache", 6380), other("db", 5433)],
            unread: None,
        })),
    };
    cockpit.update(cx, |cockpit, cx| {
        cockpit.pretend_a_log(project, "api", log());
        cockpit.pretend_services(project, PathBuf::from(FILE), news, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
        cockpit.show_services(cx);
    });
    if which == FAR {
        far(project, cockpit, cx);
    }
    let services = panel.read(cx).services().clone();
    cx.defer(move |cx| {
        services.update(cx, |view, cx| {
            match which.as_str() {
                "fell" => view.open_the_log_of("api", cx),
                FAR => view.open_the_log_of(SERVER, cx),
                _ => {}
            }
            if let Some((act, ready)) = answer(&which) {
                view.is_refused(act, ready, None, cx);
            }
        });
    });
}
