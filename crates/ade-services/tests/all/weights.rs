use ade_core::{Lack, Program};
use ade_services::ToolWeights;
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};

const REPORT: &str = "## Context Usage\n\n\
    **Model:** claude-opus-5-6  \n**Tokens:** 12.2k / 400k (3%)\n\n\
    ### Estimated usage by category\n\n\
    | Category | Tokens | Percentage |\n|----------|--------|------------|\n\
    | System prompt | 2k | 0.5% |\n| MCP tools | 1,240 | 0.3% |\n\
    | MCP tools (deferred) | 3.1k | 0.8% |\n| System tools (deferred) | 4k | 1.0% |\n\n\
    ### MCP Tools\n\n| Tool | Server | Tokens |\n|------|--------|--------|\n\
    | mcp__alpha__tool_0 | alpha | 235 |\n| mcp__beta__tool_0 | beta | 1.2k |\n\
    | mcp__alpha__tool_1 | alpha | ~165 |\n\n\
    ### Skills\n\n| Skill | Source | Tokens |\n|-------|--------|--------|\n\
    | dataviz | Built-in | ~480 |\n";

fn servers(told: &[(&str, usize)]) -> Vec<(String, usize)> {
    let owned = |(name, tokens): &(&str, usize)| ((*name).to_owned(), *tokens);
    told.iter().map(owned).collect()
}

#[test]
fn the_report_of_claude_code_is_added_up_by_server() {
    let told = ToolWeights::said(REPORT).unwrap();
    assert_eq!(told.servers, servers(&[("alpha", 400), ("beta", 1_200)]));
    assert_eq!(told.in_every_request, Some(1_240));
    assert_eq!(told.when_needed, Some(3_100));

    let empty = ToolWeights::said("## Context Usage\n\n**Tokens:** 1k / 200k").unwrap();
    assert_eq!(empty, ToolWeights::default());
    assert_eq!(ToolWeights::said("Unknown command: /context"), None);
}

#[test]
fn claude_code_is_asked_without_hooks_and_without_servers_nobody_approved() {
    let room = TempDir::new().unwrap();
    let pretend = Pretend::within(room.path());
    let claude = pretend
        .tool("claude")
        .on(&["-p", "/context"], Says::printed(REPORT))
        .ready();
    let claude = Program::at(claude);
    let told = ToolWeights::of(&claude, room.path(), &["new".to_owned()]).unwrap();
    assert_eq!(told.servers.len(), 2);
    let lines = pretend.lines();
    assert_eq!(lines.len(), 1);
    for part in [
        "--no-session-persistence",
        r#""disableAllHooks":true"#,
        r#""disabledMcpjsonServers":["new"]"#,
    ] {
        assert!(lines[0].contains(part), "{part}: {}", lines[0]);
    }

    let silent = pretend
        .tool("old")
        .on(&["-p"], Says::printed("What?\n"))
        .ready();
    let told = ToolWeights::of(&Program::at(silent), room.path(), &[]);
    assert!(matches!(told, Err(Lack::Said(_))), "{told:?}");
}
