use ade_core::{Lack, Program};
use ade_services::{ToolWeights, WeighedTool};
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
fn the_tools_of_a_server_are_those_of_the_report_under_the_name_claude_lists_it_by() {
    let report = "## Context Usage\n\n### MCP Tools\n\n\
        | Tool | Server | Tokens |\n|------|--------|--------|\n\
        | mcp__alpha__tool_0 | alpha | 235 |\n\
        | mcp__claude_ai_Mail__send_message | claude.ai Mail | 1.2k |\n\
        | mcp__plugin_work_linear__save_issue | plugin:work:linear | n/a |\n\
        | mcp__alpha__list__all | alpha | ~165 |\n";
    let told = ToolWeights::said(report).unwrap();
    let tool = |server: &str, name: &str, tokens| WeighedTool {
        server: server.to_owned(),
        name: name.to_owned(),
        tokens,
    };
    let of = |server: &str| told.tools_of(server).cloned().collect::<Vec<_>>();
    assert_eq!(
        of("alpha"),
        [
            tool("alpha", "tool_0", Some(235)),
            tool("alpha", "list__all", Some(165)),
        ]
    );
    assert_eq!(
        of("claude.ai Mail"),
        [tool("claude.ai Mail", "send_message", Some(1_200))]
    );
    assert_eq!(
        of("plugin:work:linear"),
        [tool("plugin:work:linear", "save_issue", None)]
    );
    assert_eq!(of("beta"), []);
    assert_eq!(told.weight_of("claude.ai Mail"), Some(1_200));
    assert_eq!(told.weight_of("plugin:work:linear"), None);
    assert_eq!(told.tools.len(), 4, "the head of the table is no tool");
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
