use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Program, Project, ProjectId, SessionId};
use ade_mcp::catalog;
use ade_ui::cockpit::{Cockpit, Person};
use ade_ui::connections::{Around, Tools};
use ade_ui::{Shell, ids};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};
use crate::support::board::says;
use crate::support::{cockpit, feed, frame, open, session, use_plain_shell, wait_until};

const LISTED: &str = "Checking MCP server health…\n\
    linear: https://mcp.linear.app/mcp/readonly?key=USTA_LEAK_1 (HTTP) - ! Needs authentication\n\
    docs: https://docs.example/mcp (HTTP) - ✔ Connected\n\
    assets: npx -y assets-mcp --token USTA_LEAK_2 - ✘ Failed to connect — no answer in 30 s\n\
    notes: /opt/tools/notes --root - ⏸ Pending approval (run `claude` to approve)\n\
    shy: node a.js - Not checked\n\
    off: node b.js - ⊘ Disabled\n\
    work: https://work.example (SSE) - ✘ Blocked by enterprise policy\n\
    empty:  - not configured\n\
    claude.ai Mail: https://mail.example/mcp - ✔ Connected\n\
    quiet: https://quiet.example/mcp (HTTP) - ✔ Connected\n";
pub const OWN: &str = "built-in";
const OF_THE_STAND_IN: [(&str, &str); 4] = [
    ("search_docs", "reads, by its name"),
    ("get_page", "reads, by its name"),
    ("create_page", "changes"),
    ("query", "may change"),
];

pub struct Desk {
    pub cockpit: Entity<Cockpit>,
    pub pretend: Pretend,
    pub project: ProjectId,
    pub session: SessionId,
    pub shell: Entity<Shell>,
    _room: TempDir,
}

pub struct Stand<'a> {
    pub listed: &'a str,
    pub shared: Value,
    pub is_trusted: bool,
    pub counted: Says,
}

fn report() -> String {
    let mut report = "## Context Usage\n\n### MCP Tools\n\n\
        | Tool | Server | Tokens |\n|------|--------|--------|\n"
        .to_owned();
    for (at, (name, _)) in OF_THE_STAND_IN.iter().enumerate() {
        let tokens = 100 * (at + 1);
        report.push_str(&format!("| mcp__docs__{name} | docs | {tokens} |\n"));
    }
    report.push_str("| mcp__claude_ai_Mail__send_message | claude.ai Mail | 1.2k |\n");
    report
}

fn desk(counted: Says, cx: &mut TestAppContext) -> (Desk, &mut VisualTestContext) {
    let shared = json!({
        "docs": { "url": "https://docs.example/mcp" },
        "notes": { "command": "/opt/tools/notes" },
        "quiet": { "url": "https://quiet.example/mcp" },
    });
    let stand = Stand {
        listed: LISTED,
        shared,
        is_trusted: true,
        counted,
    };
    desk_of(stand, cx)
}

pub fn desk_of<'a>(
    stand: Stand<'_>,
    cx: &'a mut TestAppContext,
) -> (Desk, &'a mut VisualTestContext) {
    let room = TempDir::new().unwrap();
    let top = room.path().canonicalize().unwrap();
    let (root, home) = (top.join("harbor"), top.join("home"));
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::create_dir_all(&home).unwrap();
    let enabled: Vec<&String> = match &stand.shared {
        Value::Object(shared) => shared.keys().filter(|name| *name != "notes").collect(),
        _ => Vec::new(),
    };
    let here = json!({
        "hasTrustDialogAccepted": stand.is_trusted,
        "enabledMcpjsonServers": enabled,
        "mcpServers": { "assets": { "command": "npx" } },
    });
    let shared = json!({ "mcpServers": stand.shared }).to_string();
    fs::write(root.join(".mcp.json"), shared).unwrap();
    let mine = json!({ "linear": { "url": "https://mcp.linear.app/mcp/readonly" } });
    let state = json!({ "mcpServers": mine, "projects": { root.to_string_lossy(): here } });
    fs::write(home.join(".claude.json"), state.to_string()).unwrap();
    let pretend = Pretend::within(&top);
    let claude: PathBuf = pretend
        .tool("claude")
        .on(&["mcp", "list"], Says::printed(stand.listed))
        .on(&["-p", "/context"], stand.counted)
        .ready();
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(2400.)));
    use_plain_shell(&shell, cx);
    let project = Project::new("harbor_app", &root);
    let running = session(&project, "Uneven splits", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(project.clone())),
        BusEvent::Session(Arc::new(running.clone())),
    ];
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        let finds = move |_: &Around| Tools {
            claude: Some(Program::at(claude.clone())),
            ..Tools::default()
        };
        cockpit.use_person(Some(Person { home, config: None }));
        let connections = cockpit.connections().clone();
        connections.update(cx, |connections, _| connections.use_tools(Arc::new(finds)));
        cockpit.show_connections_of(project.id, cx);
    });
    frame(cx);
    let desk = Desk {
        cockpit,
        pretend,
        project: project.id,
        session: running.id,
        shell,
        _room: room,
    };
    (desk, cx)
}

pub fn label(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> Option<String> {
    let id = id.into();
    frame(cx);
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        Some(found.label().unwrap_or_default().to_owned())
    })
}

pub fn press(id: impl Into<ElementId>, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

pub fn check(desk: &Desk, cx: &mut VisualTestContext) {
    press(ids::CONNECTIONS_CHECK, cx);
    wait_until(cx, "the list of servers", |cx| {
        frame(cx);
        desk.cockpit.read_with(cx, |cockpit, cx| {
            let connections = cockpit.connections().read(cx);
            connections.checked(desk.project).is_some() && !connections.is_looking()
        })
    });
}

pub fn count(desk: &Desk, cx: &mut VisualTestContext) {
    press(ids::CONNECTIONS_COUNT, cx);
    wait_until(cx, "the count of the tools", |cx| {
        frame(cx);
        desk.cockpit.read_with(cx, |cockpit, cx| {
            let weights = cockpit.connections().read(cx).weights();
            weights.of(desk.project).is_some() && !weights.is_weighing(desk.project)
        })
    });
}

#[gpui_kit::test]
fn each_card_says_its_state_where_it_comes_from_and_what_to_do(cx: &mut TestAppContext) {
    let (desk, cx) = desk(Says::printed(&report()), cx);
    assert_eq!(label(ids::connection("mcp-docs"), cx), None, "not checked");
    check(&desk, cx);
    for (card, said, way) in [
        (
            "Linear",
            "Linear, Sign in needed, mine, HTTP, mcp.linear.app",
            Some("Sign in…"),
        ),
        (
            "mcp-docs",
            "docs, Connected, from the project, HTTP, docs.example",
            None,
        ),
        (
            "mcp-assets",
            "assets, Does not answer, no answer in 30 s, mine, in this project, stdio, npx",
            Some("Check again"),
        ),
        (
            "mcp-notes",
            "notes, Waits for your approval, from the project, stdio, notes",
            Some("Open terminal"),
        ),
        (
            "mcp-shy",
            "shy, Folder not trusted, stdio, node",
            Some("Open terminal"),
        ),
        ("mcp-off", "off, Turned off, stdio, node", None),
        (
            "mcp-work",
            "work, Blocked by your organization, SSE, work.example",
            None,
        ),
        ("mcp-empty", "empty, No address", None),
        (
            "mcp-claude.ai Mail",
            "claude.ai Mail, Connected, a connector of claude.ai, HTTP, mail.example",
            None,
        ),
    ] {
        assert_eq!(label(ids::connection(card), cx).as_deref(), Some(said));
        assert_eq!(
            label(ids::connection_way(card), cx).as_deref(),
            way,
            "{card}"
        );
    }
    assert!(label(ids::connection_detail("mcp-assets"), cx).is_some());
    assert!(
        says(cx, "no answer in 30 s"),
        "what Claude said of it is on the card"
    );
    assert_eq!(
        label(ids::connection("Jira"), cx).as_deref(),
        Some("Jira, Not connected")
    );
    assert!(
        !says(cx, "USTA_LEAK"),
        "a key of an address or a command is shown"
    );
    assert_eq!(
        desk.pretend.lines(),
        ["claude mcp list"],
        "nothing was counted"
    );
}

#[gpui_kit::test]
fn the_tools_of_a_card_are_those_its_server_lists(cx: &mut TestAppContext) {
    let (desk, cx) = desk(Says::printed(&report()), cx);
    check(&desk, cx);
    assert_eq!(label(ids::connection_tools("mcp-docs"), cx), None);
    let waits = label(ids::CONNECTIONS_TOOLS, cx).unwrap();
    assert!(waits.contains("not counted yet"), "{waits}");

    count(&desk, cx);
    let sum = label(ids::connection_tools("mcp-docs"), cx);
    assert_eq!(sum.as_deref(), Some("4 tools · ≈ 1,000 tokens"));
    let first = ids::connection_tool("mcp-docs", "search_docs");
    assert_eq!(label(first.clone(), cx), None, "folded until it is asked");
    press(ids::connection_tools("mcp-docs"), cx);
    for (name, touch) in OF_THE_STAND_IN {
        let row = label(ids::connection_tool("mcp-docs", name), cx);
        assert_eq!(row, Some(format!("{name}, {touch}")), "{name}");
    }
    let stray = ids::connection_tool("mcp-docs", "send_message");
    assert_eq!(label(stray, cx), None, "a tool of another server");
    press(ids::connection_tools("mcp-docs"), cx);
    assert_eq!(label(first, cx), None, "folded again");

    let mail = label(ids::connection_tools("mcp-claude.ai Mail"), cx);
    assert_eq!(mail.as_deref(), Some("1 tool · ≈ 1,200 tokens"));
    let counted = desk.pretend.lines();
    let counted: Vec<&String> = counted.iter().filter(|line| line.contains("-p")).collect();
    assert_eq!(counted.len(), 1);
    assert!(counted[0].contains(r#""disabledMcpjsonServers":["notes"]"#));
}

#[gpui_kit::test]
fn a_server_that_gives_no_list_keeps_its_card(cx: &mut TestAppContext) {
    let (desk, cx) = desk(Says::printed(&report()), cx);
    check(&desk, cx);
    count(&desk, cx);
    let unavailable = ", The list of tools is not available";
    for card in ["Linear", "mcp-assets", "mcp-notes", "mcp-off"] {
        let said = label(ids::connection(card), cx).unwrap();
        assert!(said.ends_with(unavailable), "{card}: {said}");
        assert_eq!(label(ids::connection_tools(card), cx), None, "{card}");
    }
    let quiet = label(ids::connection("mcp-quiet"), cx).unwrap();
    assert!(
        quiet.ends_with(", Connected, but it offers no tools"),
        "{quiet}"
    );
    let docs = label(ids::connection("mcp-docs"), cx).unwrap();
    assert!(docs.ends_with("docs.example, 4 tools"), "{docs}");
    assert!(says(cx, "The list of tools is not available"));
}

#[gpui_kit::test]
fn a_count_that_failed_breaks_no_card(cx: &mut TestAppContext) {
    let (desk, cx) = desk(Says::printed("What?\n"), cx);
    check(&desk, cx);
    count(&desk, cx);
    let line = label(ids::CONNECTIONS_TOOLS, cx).unwrap();
    assert_eq!(line, "Claude Code did not count the tokens");
    for card in ["Linear", "mcp-docs", "mcp-assets"] {
        let said = label(ids::connection(card), cx).unwrap();
        assert!(
            said.ends_with(", The list of tools is not available"),
            "{said}"
        );
    }
    let docs = label(ids::connection("mcp-docs"), cx).unwrap();
    assert!(
        docs.starts_with("docs, Connected, from the project"),
        "{docs}"
    );
    assert!(label(ids::connection_tools(OWN), cx).is_some());
    assert_eq!(
        label(ids::CONNECTIONS_COUNT, cx).as_deref(),
        Some("Count again")
    );
}

#[gpui_kit::test]
fn the_server_of_usta_stands_beside_the_others_as_its_own(cx: &mut TestAppContext) {
    let (desk, cx) = desk(Says::printed(&report()), cx);
    let own = label(ids::connection(OWN), cx).unwrap();
    let many = catalog::entries().len();
    let wanted = format!("usta, Built in, Usta’s own, stdio, {many} tools");
    assert_eq!(own, wanted);
    let sum = label(ids::connection_tools(OWN), cx).unwrap();
    assert!(sum.starts_with(&format!("{many} tools · ≈ ")), "{sum}");
    press(ids::connection_tools(OWN), cx);
    let tap = label(ids::connection_tool(OWN, catalog::DEVICE_TAP), cx);
    assert_eq!(tap.as_deref(), Some("device_tap, Tap the screen"));
    for entry in catalog::entries() {
        let row = label(ids::connection_tool(OWN, entry.name), cx);
        assert!(row.is_some(), "{}", entry.name);
    }
    assert!(desk.pretend.lines().is_empty(), "looking asks nobody");
    assert_eq!(label(ids::CONNECTIONS_TOOLS, cx), None, "nothing to count");
}

#[gpui_kit::test]
fn a_card_speaks_the_language_of_the_window(cx: &mut TestAppContext) {
    for (tongue, card, tools, touch) in [
        (
            Tongue::Russian,
            "docs, Подключено, из проекта, HTTP, docs.example, 4 инструмента",
            "4 инструмента · ≈ 1\u{a0}000 токенов",
            "create_page, меняет",
        ),
        (
            Tongue::Kazakh,
            "docs, Қосылған, жобадан, HTTP, docs.example, 4 құрал",
            "4 құрал · ≈ 1\u{a0}000 токен",
            "create_page, өзгертеді",
        ),
    ] {
        let _here = here(tongue);
        let (desk, cx) = desk(Says::printed(&report()), cx);
        check(&desk, cx);
        count(&desk, cx);
        assert_eq!(
            label(ids::connection("mcp-docs"), cx).as_deref(),
            Some(card)
        );
        let sum = label(ids::connection_tools("mcp-docs"), cx);
        assert_eq!(sum.as_deref(), Some(tools));
        press(ids::connection_tools("mcp-docs"), cx);
        let row = label(ids::connection_tool("mcp-docs", "create_page"), cx);
        assert_eq!(row.as_deref(), Some(touch));
    }
}
