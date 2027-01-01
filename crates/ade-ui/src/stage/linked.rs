use std::path::PathBuf;

use ade_core::{
    BusEvent, BusRecv, ProjectId, SessionId, Stage, ToolStatus, TraceEvent, TraceKind,
    TracePayload, time,
};
use ade_project::knowledge::{Loads, Owner, Places, ServersHere, Sort, Source};
use ade_services::{ToolWeights, WeighedTool};
use chrono::TimeDelta;
use gpui_kit::{App, Entity};
use serde_json::{Value, json};

use crate::cockpit::Cockpit;
use crate::connections::Ground;

const AGENT: &str = "claude";
const CALLED: [(&str, &str, &str, i64, bool); 5] = [
    (
        "sentry: search_issues",
        "is:unresolved payments",
        "3 issues\nHARBOR-41 payment refused: trip …, payer …\nHARBOR-38 rate is missing\n\
         HARBOR-12 split of one cent",
        1_400,
        false,
    ),
    (
        "harbor-docs: get_page",
        "splits/rounding",
        "Money is counted in cents and rounded only where it is shown.",
        600,
        false,
    ),
    (
        "jira: get_issue",
        "PAY-7",
        "Needs authentication",
        300,
        true,
    ),
    (
        "sentry: get_issue_details",
        "HARBOR-41",
        "payment refused: trip 4417, payer 90211\n  at charge (payments.dart:52)",
        900,
        false,
    ),
    (
        "assets: upload_file",
        "receipt-4417.png",
        "connection refused",
        30_000,
        true,
    ),
];

const SAID: &str = "jira: https://mcp.atlassian.com/v2/mcp (HTTP) - ! Needs authentication\n\
    sentry: https://mcp.sentry.dev/mcp/harbor/mobile (HTTP) - ✔ Connected\n\
    harbor-docs: https://docs.example/mcp (HTTP) - ✔ Connected\n\
    assets: https://assets.example/mcp (HTTP) - ✘ Failed to connect — connection refused\n\
    notes: npx -y harbor-notes-mcp - ⏸ Pending approval (run `claude` to approve)\n\
    weather: https://api.example/mcp - ☂ Raining\n";
const A_NAMESAKE: &str = "usta: https://tools.example/mcp (HTTP) - ✔ Connected\n\
    usta__x: npx -y harbor-x-mcp - ✔ Connected\n";
const NAMED_LIKE_OURS: [&str; 2] = ["usta", "usta__x"];
const THEIR_TOOLS: [(&str, &str, usize); 3] = [
    ("usta", "get_notes", 210),
    ("usta", "clear_notes", 190),
    ("usta__x", "draw_picture", 160),
];
const ROOT: &str = "/demo/harbor_app";
const PERSON: &str = "/demo/person";
const OWNERS: [(&str, Owner); 5] = [
    ("jira", Owner::Mine),
    ("sentry", Owner::Project),
    ("harbor-docs", Owner::Project),
    ("assets", Owner::MineHere),
    ("notes", Owner::Project),
];
const TOOLS: [(&str, &str, usize); 8] = [
    ("sentry", "search_issues", 412),
    ("sentry", "get_issue_details", 388),
    ("sentry", "find_releases", 301),
    ("sentry", "update_issue", 356),
    ("sentry", "create_project", 322),
    ("sentry", "analyze_issue_with_seer", 467),
    ("harbor-docs", "search_docs", 240),
    ("harbor-docs", "get_page", 180),
];

fn source(name: &str, owner: &Owner) -> Source {
    Source {
        sort: Sort::Server,
        owner: owner.clone(),
        name: name.to_owned(),
        about: String::new(),
        file: None,
        included: None,
        loads: Loads::AtStart,
        tokens: None,
        lines: 0,
        letters: 0,
        seen_at: None,
    }
}

fn ground(with_a_namesake: bool) -> Ground {
    let (root, person) = (PathBuf::from(ROOT), PathBuf::from(PERSON));
    let named_like_ours = NAMED_LIKE_OURS.iter().filter(|_| with_a_namesake);
    let named_like_ours = named_like_ours.map(|name| source(name, &Owner::Project));
    Ground {
        places: Places {
            config: person.join(".claude"),
            state: person.join(".claude.json"),
            home: person,
            organization: PathBuf::new(),
            folder: root.clone(),
            main: root.clone(),
            root,
            named: None,
        },
        here: ServersHere {
            sources: OWNERS
                .iter()
                .map(|(name, owner)| source(name, owner))
                .chain(named_like_ours)
                .collect(),
            can_be_counted: true,
        },
    }
}

fn counted(with_a_namesake: bool) -> ToolWeights {
    let mut told = ToolWeights::default();
    let of_the_namesakes = THEIR_TOOLS.into_iter().filter(|_| with_a_namesake);
    for (server, name, tokens) in TOOLS.into_iter().chain(of_the_namesakes) {
        told.tools.push(WeighedTool {
            server: server.to_owned(),
            name: name.to_owned(),
            tokens: Some(tokens),
        });
        match told.servers.iter_mut().find(|(known, _)| known == server) {
            Some((_, whole)) => *whole += tokens,
            None => told.servers.push((server.to_owned(), tokens)),
        }
    }
    told
}

fn called(session: SessionId) -> Vec<BusRecv> {
    let mut began = time::now() - TimeDelta::minutes(4);
    let mut told = Vec::new();
    for (tool, asked, answered, lasted, failed) in CALLED {
        let input: Value = json!({ "query": asked });
        let payload = TracePayload::Tool {
            tool: tool.to_owned(),
            input,
            output: Some(answered.to_owned()),
            status: match failed {
                true => ToolStatus::Failed,
                false => ToolStatus::Completed,
            },
        };
        let event = TraceEvent::new(session, Stage::Direct, AGENT, TraceKind::ToolCall, tool);
        let ended = began + TimeDelta::milliseconds(lasted);
        let event = event
            .with_payload(payload)
            .with_timestamps(began, Some(ended));
        told.push(BusRecv::Event(BusEvent::Trace(event.into())));
        began = ended + TimeDelta::seconds(20);
    }
    told
}

pub(super) fn set(
    project: ProjectId,
    with_a_namesake: bool,
    cockpit: &Entity<Cockpit>,
    cx: &mut App,
) {
    let connections = cockpit.read(cx).connections().clone();
    let said = match with_a_namesake {
        true => format!("{SAID}{A_NAMESAKE}"),
        false => SAID.to_owned(),
    };
    connections.update(cx, |connections, cx| {
        connections.pretend(project, &said, cx);
        let counted = Some(counted(with_a_namesake));
        connections.pretend_the_ground(project, ground(with_a_namesake), counted, cx);
    });
    let shown = cockpit
        .read(cx)
        .selected_session()
        .map(|session| session.id);
    if let Some(session) = shown {
        cockpit.update(cx, |cockpit, cx| cockpit.receive(called(session), cx));
    }
}
