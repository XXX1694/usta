use std::path::Path;
use std::time::Duration;

use ade_core::{Lack, Program, plain};
use serde_json::json;

const PATIENCE: Duration = Duration::from_secs(120);
const TOOLS: &str = "### MCP Tools";
const HEADING: char = '#';
const EVERY_REQUEST: &str = "MCP tools";
const WHEN_NEEDED: &str = "MCP tools (deferred)";
const NO_REPORT: &str = "Claude Code gave no report on the context";
const REPORT: &str = "## Context Usage";
const OF_A_SERVER: &str = "mcp__";
const AFTER_THE_SERVER: &str = "__";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeighedTool {
    pub server: String,
    pub name: String,
    pub tokens: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolWeights {
    pub servers: Vec<(String, usize)>,
    pub tools: Vec<WeighedTool>,
    pub in_every_request: Option<usize>,
    pub when_needed: Option<usize>,
}

pub fn as_in_a_tool(name: &str) -> String {
    let kept = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
    let spelled = |letter| if kept(letter) { letter } else { '_' };
    name.chars().map(spelled).collect()
}

fn own_name(tool: &str, server: &str) -> String {
    let inside = tool.strip_prefix(OF_A_SERVER);
    let after = inside.and_then(|inside| inside.strip_prefix(as_in_a_tool(server).as_str()));
    let own = after.and_then(|after| after.strip_prefix(AFTER_THE_SERVER));
    own.filter(|own| !own.is_empty()).unwrap_or(tool).to_owned()
}

impl ToolWeights {
    pub fn said(said: &str) -> Option<Self> {
        let said = plain(said);
        let mut told = Self::default();
        let mut is_in_the_tools = false;
        let mut is_a_report = false;
        for line in said.lines().map(str::trim) {
            is_a_report |= line == REPORT;
            if line.starts_with(HEADING) {
                is_in_the_tools = line == TOOLS;
            }
            match (cells(line).as_slice(), is_in_the_tools) {
                ([tool, server, weight], true) => told.add(tool, server, weight),
                ([EVERY_REQUEST, weight, _], false) => told.in_every_request = tokens(weight),
                ([WHEN_NEEDED, weight, _], false) => told.when_needed = tokens(weight),
                _ => {}
            }
        }
        is_a_report.then_some(told)
    }

    fn add(&mut self, tool: &str, server: &str, weight: &str) {
        let tokens = tokens(weight);
        if tool.starts_with(OF_A_SERVER) {
            self.tools.push(WeighedTool {
                server: server.to_owned(),
                name: own_name(tool, server),
                tokens,
            });
        }
        let Some(tokens) = tokens else {
            return;
        };
        match self.servers.iter_mut().find(|(name, _)| name == server) {
            Some((_, whole)) => *whole += tokens,
            None => self.servers.push((server.to_owned(), tokens)),
        }
    }

    pub fn tools_of<'a>(&'a self, server: &str) -> impl Iterator<Item = &'a WeighedTool> {
        let wanted = as_in_a_tool(server);
        let is_its = move |tool: &&WeighedTool| as_in_a_tool(&tool.server) == wanted;
        self.tools.iter().filter(is_its)
    }

    pub fn weight_of(&self, server: &str) -> Option<usize> {
        let wanted = as_in_a_tool(server);
        let mut its = self.servers.iter();
        let found = its.find(|(name, _)| as_in_a_tool(name) == wanted);
        found.map(|(_, tokens)| *tokens)
    }

    pub fn of(claude: &Program, root: &Path, not_to_start: &[String]) -> Result<Self, Lack> {
        let claude = claude.clone().in_folder(root).unattended();
        let settings = json!({
            "disableAllHooks": true,
            "disabledMcpjsonServers": not_to_start,
        });
        let settings = settings.to_string();
        let asks = [
            "-p",
            "/context",
            "--no-session-persistence",
            "--settings",
            &settings,
        ];
        let answer = claude.asked(&asks, PATIENCE)?;
        Self::said(&answer.text()).ok_or_else(|| Lack::Said(NO_REPORT.to_owned()))
    }
}

fn cells(line: &str) -> Vec<&str> {
    let inside = line
        .strip_prefix('|')
        .and_then(|line| line.strip_suffix('|'));
    inside.map_or_else(Vec::new, |inside| {
        inside.split('|').map(str::trim).collect()
    })
}

fn tokens(said: &str) -> Option<usize> {
    let said = said
        .trim_start_matches(['~', '<', '≈', ' '])
        .replace(',', "");
    let (number, times) = match said.strip_suffix(['k', 'K']) {
        Some(number) => (number, 1_000.),
        None => match said.strip_suffix(['m', 'M']) {
            Some(number) => (number, 1_000_000.),
            None => (said.as_str(), 1.),
        },
    };
    let number: f64 = number.parse().ok()?;
    let is_a_count = number.is_finite() && number >= 0.;
    is_a_count.then_some((number * times).round() as usize)
}
