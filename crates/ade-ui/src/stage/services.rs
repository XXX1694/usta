use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{Lack, ProjectId};
use ade_services::{
    Act, Blueprint, Condition, Danger, Holder, Line, News, Other, Page, Part, Plan, Port, Ready,
    Seen, Service, Taken,
};
use gpui_kit::{App, Entity};

use super::phones::named_in;
use crate::cockpit::{Cockpit, PanelTab};
use crate::panel::Panel;

const WHICH: &str = "USTA_STAGE_SERVICES";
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
                print: String::new(),
                plans: vec![plan("db", Vec::new()), plan("worker", vec![socket])],
            };
            Some((Act::StartAll, Ready::Differs(file)))
        }
        _ => None,
    }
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
    let services = panel.read(cx).services().clone();
    cx.defer(move |cx| {
        services.update(cx, |view, cx| {
            if which == "fell" {
                view.open_the_log_of("api", cx);
            }
            if let Some((act, ready)) = answer(&which) {
                view.is_refused(act, ready, None, cx);
            }
        });
    });
}
