use std::path::PathBuf;
use std::sync::Arc;

use ade_core::Program;
use ade_project::knowledge::about;
use ade_ui::connections::{Around, Tools};
use ade_ui::project::knowledge::{Fold, Line};
use gpui_kit::{TestAppContext, VisualTestContext};
use serde_json::json;
use tempfile::TempDir;

use crate::knowledge::{Reader, reader, write};
use crate::pretend::{Pretend, Says};
use crate::support::{frame, wait_until};

const REPORT: &str = "## Context Usage\n\n\
    | Category | Tokens | Percentage |\n|---|---|---|\n\
    | MCP tools (deferred) | 1.4k | 0.8% |\n\n\
    ### MCP Tools\n\n| Tool | Server | Tokens |\n|---|---|---|\n\
    | mcp__clock__now | clock | 1,100 |\n| mcp__clock__zone | clock | 100 |\n\
    | mcp__board__draw | board | 235 |\n";

const OF_A_NAMESAKE: &str = "| mcp__usta__wipe_all | usta | 700 |\n\
    | mcp__usta__x__get_notes | usta__x | 90 |\n";
const NOT_OURS: &str = "Not Usta’s own server, although it carries the name";
const LOOKS_LIKE_OURS: &str = "Not Usta’s own server, although its name looks like Usta’s";

fn desk(is_trusted: bool, cx: &mut TestAppContext) -> (Reader, Pretend, &mut VisualTestContext) {
    desk_told(REPORT, is_trusted, cx)
}

fn desk_told<'a>(
    report: &str,
    is_trusted: bool,
    cx: &'a mut TestAppContext,
) -> (Reader, Pretend, &'a mut VisualTestContext) {
    let room = TempDir::new().unwrap().keep();
    let pretend = Pretend::within(&room);
    let claude: PathBuf = pretend
        .tool("claude")
        .on(&["-p", "/context"], Says::printed(report))
        .ready();
    let (reader, cx) = reader(
        |project, home| {
            let servers = json!({ "board": { "command": "x" }, "off": { "command": "x" } });
            let servers = json!({ "mcpServers": servers });
            write(project, ".mcp.json", &servers.to_string());
            let root = project.canonicalize().unwrap();
            let here = json!({
                "hasTrustDialogAccepted": is_trusted,
                "enabledMcpjsonServers": ["board"],
                "disabledMcpjsonServers": ["off"],
            });
            let mine = json!({ "clock": { "command": "x" }, "mute": { "command": "x" } });
            let state = json!({ "mcpServers": mine, "projects": { root.to_string_lossy(): here } });
            write(home, ".claude.json", &state.to_string());
        },
        cx,
    );
    reader.desk.cockpit.update(cx, |cockpit, cx| {
        let finds = move |_: &Around| Tools {
            claude: Some(Program::at(claude.clone())),
            ..Tools::default()
        };
        let connections = cockpit.connections().clone();
        connections.update(cx, |connections, _| connections.use_tools(Arc::new(finds)));
    });
    frame(cx);
    reader.unfold(Fold::Servers, cx);
    (reader, pretend, cx)
}

fn rights(lines: &[Line]) -> Vec<(String, Option<String>)> {
    let inside = lines.iter().filter(|line| line.id.starts_with("servers-"));
    let rows = inside.filter(|line| !line.is_long && !line.is_a_word);
    rows.map(|line| (line.name.clone(), line.right.clone()))
        .collect()
}

fn figure(said: Option<&str>) -> usize {
    let digits = said.unwrap_or_default().chars();
    let digits: String = digits.filter(char::is_ascii_digit).collect();
    digits.parse().unwrap()
}

#[gpui_kit::test]
fn the_page_counts_the_tools_of_servers_only_when_asked(cx: &mut TestAppContext) {
    let (reader, pretend, cx) = desk(true, cx);
    let before = reader.lines(cx);
    let no_data = Some("no data".to_owned());
    let own = rights(&before)
        .into_iter()
        .find(|(name, _)| name == "usta")
        .unwrap();
    let own = figure(own.1.as_deref());
    assert!(own > 1_000, "{own}");
    for name in ["board", "clock", "mute"] {
        let known = (name.to_owned(), no_data.clone());
        assert!(rights(&before).contains(&known), "{name}");
    }
    let share = before.iter().any(|line| line.id == "servers-share");
    assert!(share, "what goes into a request is said to be unknown");
    assert!(pretend.lines().is_empty(), "looking starts nothing");

    reader.press("Count the tokens", cx);
    wait_until(cx, "the count", |cx| {
        let lines = reader.lines(cx);
        lines.iter().any(|line| line.id == "servers-counted")
    });
    let after = reader.lines(cx);
    let told = rights(&after);
    let of = |name: &str| {
        let (_, right) = told.iter().find(|(known, _)| known == name).unwrap();
        right.clone()
    };
    assert_eq!(of("clock").as_deref(), Some("≈ 1,200"));
    assert_eq!(of("board").as_deref(), Some("≈ 240"));
    assert_eq!(of("mute"), no_data);
    assert_eq!(of("off"), None, "a server that is off costs nothing");
    let head = after.iter().find(|line| line.id == "servers").unwrap();
    assert_eq!(figure(head.right.as_deref()), about(own + 1_200 + 235));
    assert!(
        head.note
            .as_deref()
            .unwrap()
            .contains("no data for 1 server")
    );
    let later = after.iter().find(|line| line.id == "servers-later");
    assert!(later.unwrap().name.contains("1,400"));
    assert_eq!(pretend.lines().len(), 1);
    assert!(pretend.lines()[0].contains(r#""disabledMcpjsonServers":["off"]"#));
}

#[gpui_kit::test]
fn a_counted_server_named_like_ours_is_a_row_of_its_own_and_says_so(cx: &mut TestAppContext) {
    let report = format!("{REPORT}{OF_A_NAMESAKE}");
    let (reader, _pretend, cx) = desk_told(&report, true, cx);
    reader.press("Count the tokens", cx);
    wait_until(cx, "the count", |cx| {
        let lines = reader.lines(cx);
        lines.iter().any(|line| line.id == "servers-counted")
    });
    let lines = reader.lines(cx);
    let named = |name: &str| -> Vec<&Line> {
        let inside = lines.iter().filter(|line| line.id.starts_with("servers-"));
        inside.filter(|line| line.name == name).collect()
    };
    let [own, theirs] = named("usta")[..] else {
        panic!("two rows carry the name: {:?}", named("usta"));
    };
    assert!(figure(own.right.as_deref()) > 1_000, "{own:?}");
    assert_eq!(own.note, None, "our own one is warned of nothing");
    assert_eq!(theirs.right.as_deref(), Some("≈ 700"));
    assert_eq!(theirs.note.as_deref(), Some(NOT_OURS));
    let [alike] = named("usta__x")[..] else {
        panic!("{:?}", named("usta__x"));
    };
    assert_eq!(alike.right.as_deref(), Some("≈ 90"));
    assert_eq!(alike.note.as_deref(), Some(LOOKS_LIKE_OURS));
    let [board] = named("board")[..] else {
        panic!("{:?}", named("board"));
    };
    assert_eq!(board.note, None);
}

#[gpui_kit::test]
fn a_folder_nobody_trusted_offers_no_count(cx: &mut TestAppContext) {
    let (reader, pretend, cx) = desk(false, cx);
    let lines = reader.lines(cx);
    assert!(lines.iter().any(|line| line.id == "servers-trust"));
    assert!(!lines.iter().any(|line| line.id == "servers-count"));
    assert!(pretend.lines().is_empty());
}
