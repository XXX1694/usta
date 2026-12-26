use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use ade_core::{Environment, Guest, Program, SessionId};
use serde::Deserialize;

use crate::lacks::Lacks;

const WRITTEN: &str = include_str!("agents.toml");
const SHELL: &str = "/bin/sh";
const OWN: &str = "own-";
const KEYS_OF_OTHERS: [&str; 10] = [
    "ANTHROPIC_",
    "ANTIGRAVITY_",
    "CLAUDE",
    "CLOUDSDK_",
    "CODEX_",
    "GEMINI_",
    "GOOGLE_",
    "OPENAI_",
    "OPENROUTER_",
    "USTA_",
];
const NEVER: [&str; 3] = ["ANTHROPIC_", "CLAUDE", "USTA_"];

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Described {
    pub id: String,
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub install: Option<String>,
    #[serde(default)]
    pub update: Option<String>,
    #[serde(default)]
    pub always_asks: bool,
    #[serde(default)]
    pub needs_a_key: bool,
    #[serde(default)]
    pub titles_are_commands: bool,
    #[serde(default)]
    pub is_untried: bool,
    #[serde(default)]
    pub(crate) settings: Option<String>,
    #[serde(default)]
    keys: Vec<String>,
}

#[derive(Default, Deserialize)]
struct All {
    #[serde(default)]
    agent: Vec<Described>,
}

pub fn known() -> &'static [Described] {
    static KNOWN: LazyLock<Vec<Described>> = LazyLock::new(|| {
        let all: Result<All, _> = toml::from_str(WRITTEN);
        let all = all.inspect_err(|error| tracing::error!(%error, "the list of agents is broken"));
        all.unwrap_or_default().agent
    });
    &KNOWN
}

pub fn named(id: &str) -> Option<&'static Described> {
    known().iter().find(|agent| agent.id == id)
}

impl Described {
    pub fn own_guest(name: &str, line: &str) -> Option<Guest> {
        let own = Self::own(name, line)?;
        Some(own.guest().run_by(line.trim()))
    }

    pub fn own(name: &str, line: &str) -> Option<Self> {
        let (name, line) = (name.trim(), line.trim());
        let id: String = name
            .chars()
            .filter(|sign| sign.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect();
        let is_whole = !id.is_empty() && !line.is_empty() && !line.contains('\n');
        is_whole.then(|| Self {
            id: format!("{OWN}{id}"),
            name: name.to_owned(),
            command: SHELL.to_owned(),
            args: vec!["-c".to_owned(), ["exec", line].join(" ")],
            install: None,
            update: None,
            always_asks: false,
            needs_a_key: false,
            titles_are_commands: false,
            is_untried: false,
            settings: None,
            keys: Vec::new(),
        })
    }

    pub fn guest(&self) -> Guest {
        Guest::named(&self.id, &self.name).always_asking(self.always_asks)
    }

    fn is_own(&self) -> bool {
        self.id.starts_with(OWN)
    }

    fn may_see(&self, name: &str) -> bool {
        let begins = |known: &[&str]| known.iter().any(|known| name.starts_with(known));
        let is_its_own = self.keys.iter().any(|known| name.starts_with(known));
        match self.is_own() {
            true => !begins(&NEVER),
            false => is_its_own || !begins(&KEYS_OF_OTHERS),
        }
    }

    pub fn command(
        &self,
        environment: &Environment,
        folder: &Path,
        session: SessionId,
    ) -> Result<Command, Lacks> {
        let environment = environment.only(|name| self.may_see(name));
        let program = match self.command.contains('/') {
            true => Some(self.command.clone().into()),
            false => environment.finds(&self.command),
        };
        let program = program.ok_or(Lacks::Program)?;
        let args: Vec<&str> = self.args.iter().map(String::as_str).collect();
        let program = Program::at(program).within(environment).in_folder(folder);
        let mut command = program.command(&args);
        command.env(ade_bridge::SESSION_VARIABLE, session.to_string());
        Ok(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_read_and_each_agent_can_be_named() {
        let ids: Vec<&str> = known().iter().map(|agent| agent.id.as_str()).collect();
        assert_eq!(ids, ["gemini"]);
        let gemini = named("gemini").unwrap();
        assert!(gemini.always_asks && gemini.install.is_some());
        assert!(gemini.titles_are_commands, "it sends no other command");
    }

    #[test]
    fn an_agent_sees_its_own_keys_and_nobody_elses() {
        let gemini = named("gemini").unwrap();
        for own in ["GEMINI_API_KEY", "GOOGLE_CLOUD_PROJECT", "HOME", "PATH"] {
            assert!(gemini.may_see(own), "{own}");
        }
        for other in [
            "ANTHROPIC_API_KEY",
            "CLAUDECODE",
            "OPENAI_API_KEY",
            "USTA_TOKEN",
        ] {
            assert!(!gemini.may_see(other), "{other}");
        }
        let own = Described::own("Open Code", "opencode acp").unwrap();
        assert!(own.may_see("OPENAI_API_KEY") && !own.may_see("ANTHROPIC_API_KEY"));
    }

    #[test]
    fn an_agent_of_the_person_needs_a_name_and_a_line() {
        let own = Described::own(" Open Code ", " opencode acp ").unwrap();
        assert_eq!(
            (own.id.as_str(), own.name.as_str()),
            ("own-opencode", "Open Code")
        );
        assert_eq!(own.args, ["-c", "exec opencode acp"]);
        for (name, line) in [("", "x"), ("x", ""), ("!", "x"), ("x", "a\nrm b")] {
            assert_eq!(Described::own(name, line), None);
        }
    }
}
