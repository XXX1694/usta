mod known;
mod line;
mod weights;

use std::fs;
use std::path::Path;
use std::time::Duration;

use ade_core::veil::scrubbed_lines;
use ade_core::{Lack, Program, plain};
use serde_json::Value;

pub use known::{Known, SentryPlace, TaskLink, signs_in};
pub use weights::{ToolWeights, WeighedTool, as_in_a_tool};

const PATIENCE: Duration = Duration::from_secs(60);
const LISTS: [&str; 2] = ["mcp", "list"];
const DIAGNOSTICS: &str = "MCP config diagnostics";
const NOTHING_IS_SET_UP: &str = "No MCP servers configured";
const HEALTH: &str = "Checking MCP server health";
const SHARED_FILE: &str = ".mcp.json";
const SERVERS: &str = "mcpServers";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Connected,
    NeedsSignIn,
    DoesNotAnswer,
    WaitsForApproval,
    IsNotTrusted,
    IsOff,
    IsBlocked,
    HasNoAddress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Http,
    Sse,
    WebSocket,
    Stdio,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpServer {
    pub name: String,
    pub place: String,
    pub known: Option<Known>,
    pub standing: Standing,
    pub transport: Option<Transport>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct McpServers {
    pub servers: Vec<McpServer>,
    pub unknown: Vec<String>,
    pub warnings: Vec<String>,
}

impl McpServers {
    pub fn said(said: &str, names: &[String]) -> Self {
        let said = plain(said);
        let mut lines = said.lines().map(str::trim);
        let mut told = Self::default();
        for line in lines.by_ref() {
            if line.starts_with(DIAGNOSTICS) {
                break;
            }
            let is_no_server = [NOTHING_IS_SET_UP, HEALTH]
                .iter()
                .any(|words| line.starts_with(words));
            if line.is_empty() || is_no_server {
                continue;
            }
            match line::read(line, names) {
                Ok(server) => told.servers.push(server),
                Err(line) => told.unknown.push(line),
            }
        }
        let rest: Vec<&str> = lines.filter(|line| !line.is_empty()).collect();
        told.warnings = scrubbed_lines(&rest.join("\n"))
            .iter()
            .map(|line| line::without_addresses(line))
            .collect();
        told
    }

    pub fn of(claude: &Program, root: &Path) -> Result<Self, Lack> {
        let claude = claude.clone().in_folder(root).unattended();
        let answer = claude.asked(&LISTS, PATIENCE)?;
        Ok(Self::said(&answer.text(), &names_in(root)))
    }

    pub fn of_the(&self, known: Known) -> Option<&McpServer> {
        let mut all = self.servers.iter().filter(|it| it.known == Some(known));
        let first = all.clone().next();
        all.find(|it| it.standing == Standing::Connected).or(first)
    }
}

fn names_in(root: &Path) -> Vec<String> {
    let text = fs::read_to_string(root.join(SHARED_FILE)).unwrap_or_default();
    let told: Value = serde_json::from_str(&text).unwrap_or_default();
    let servers = told.get(SERVERS).and_then(Value::as_object);
    servers.map_or_else(Vec::new, |servers| servers.keys().cloned().collect())
}
