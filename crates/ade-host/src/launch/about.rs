use std::path::PathBuf;

use ade_core::AgentKind;
use ade_terminal::SpawnOptions;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SETUP_TAB: &str = "Setup";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "of", rename_all = "snake_case")]
pub enum From {
    Agent(AgentKind, Option<String>),
    Preset(String),
    Line(String),
    Server(String),
    Log(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    pub from: From,
    pub program: String,
    pub args: Vec<String>,
    pub directory: PathBuf,
}

impl From {
    pub fn about(self, options: &SpawnOptions) -> Value {
        let about = About {
            from: self,
            program: options.command.program.clone(),
            args: options.command.args.clone(),
            directory: options.working_directory.clone().unwrap_or_default(),
        };
        serde_json::to_value(about).unwrap_or_default()
    }
}

pub(crate) fn is_an_agent(about: &Value) -> bool {
    let about = About::deserialize(about);
    about.is_ok_and(|about| matches!(about.from, From::Agent(..)))
}
