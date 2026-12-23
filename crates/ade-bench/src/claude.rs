use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

const KEPT: [&str; 7] = ["HOME", "USER", "LOGNAME", "PATH", "SHELL", "LANG", "TMPDIR"];
const PATIENT: (&str, &str) = ("CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS", "0");
const QUIET: [(&str, &str); 4] = [
    ("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1"),
    ("ENABLE_CLAUDEAI_MCP_SERVERS", "false"),
    ("DISABLE_AUTOUPDATER", "1"),
    ("TERM", "dumb"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Launch {
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug)]
pub struct Agent<'a> {
    pub model: &'a str,
    pub effort: &'a str,
    pub budget_usd: f64,
    pub with_plugins: bool,
}

impl Agent<'_> {
    pub fn command(&self, repo: &Path, prompt: &str, launch: &Launch) -> Command {
        let mut command = Command::new("claude");
        command.current_dir(repo).env_clear();
        for name in KEPT {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        command
            .arg("--print")
            .arg(prompt)
            .args(["--output-format", "stream-json", "--verbose"])
            .args(["--permission-mode", "auto", "--permission-prompts", "none"])
            .args(["--model", self.model, "--effort", self.effort])
            .args(["--max-budget-usd", &format!("{:.2}", self.budget_usd)])
            .arg("--no-session-persistence");
        if !self.with_plugins {
            command
                .args(["--setting-sources", "project,local"])
                .arg("--strict-mcp-config")
                .envs(QUIET);
        }
        command.args(&launch.args).envs(&launch.env).envs([PATIENT]);
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|word| word.to_string_lossy().into_owned())
            .collect()
    }

    fn agent(with_plugins: bool) -> Agent<'static> {
        Agent {
            model: "opus",
            effort: "high",
            budget_usd: 4.0,
            with_plugins,
        }
    }

    #[test]
    fn the_person_s_own_setup_stays_out_unless_it_is_asked_for() {
        let launch = Launch {
            args: vec!["--mcp-config".to_owned(), "{}".to_owned()],
            env: BTreeMap::from([("USTA_SESSION".to_owned(), "s-1".to_owned())]),
        };
        let clean = words(&agent(false).command(Path::new("/work"), "Fix it", &launch));
        assert!(clean.contains(&"--strict-mcp-config".to_owned()));
        assert!(clean.contains(&"project,local".to_owned()));
        assert!(clean.ends_with(&["--mcp-config".to_owned(), "{}".to_owned()]));
        let own = words(&agent(true).command(Path::new("/work"), "Fix it", &launch));
        assert!(!own.contains(&"--strict-mcp-config".to_owned()));
        assert!(!own.contains(&"--setting-sources".to_owned()));
    }

    #[test]
    fn a_run_has_a_budget_and_leaves_no_transcript() {
        let words = words(&agent(false).command(Path::new("/work"), "x", &Launch::default()));
        assert!(
            words
                .windows(2)
                .any(|it| it == ["--max-budget-usd", "4.00"])
        );
        assert!(words.contains(&"--no-session-persistence".to_owned()));
    }

    #[test]
    fn a_worker_in_the_background_may_take_longer_than_ten_minutes() {
        let command = agent(false).command(Path::new("/work"), "x", &Launch::default());
        let told = command.get_envs().any(|(name, value)| {
            name == PATIENT.0 && value.is_some_and(|value| value == PATIENT.1)
        });
        assert!(told);
    }
}
