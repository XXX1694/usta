use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_bridge::Forwarder;
use serde_json::{Value, json};

use crate::agents::Described;

const OF_GEMINI: &str = "gemini";
const POINTS_TO_IT: &str = "GEMINI_CLI_SYSTEM_SETTINGS_PATH";
const OF_THE_MAC: &str = "/Library/Application Support/GeminiCli/settings.json";
const FOLDER: &str = "acp";
const FILE: &str = "gemini.json";
const ACTING_TOOLS: &str = "run_shell_command|write_file|replace|mcp_.*";
const HOOK_MAY_TAKE: u32 = 10_000;

fn settings(forwarder: &Forwarder) -> Value {
    let hook = json!({
        "type": "command",
        "name": "usta",
        "command": forwarder.command("guard", "BeforeTool"),
        "timeout": HOOK_MAY_TAKE,
    });
    json!({
        "security": { "disableAlwaysAllow": true, "disableYoloMode": true },
        "hooksConfig": { "enabled": true },
        "hooks": { "BeforeTool": [{ "matcher": ACTING_TOOLS, "hooks": [hook] }] },
    })
}

fn is_ruled_by_somebody(command: &Command, of_the_mac: &Path) -> bool {
    let mut known = command.get_envs();
    of_the_mac.exists() || known.any(|(name, value)| name == POINTS_TO_IT && value.is_some())
}

fn write(home: &Path, forwarder: &Forwarder) -> io::Result<PathBuf> {
    let folder = home.join(FOLDER);
    std::fs::create_dir_all(&folder)?;
    let file = folder.join(FILE);
    let fresh = folder.join(format!("{FILE}.{}", std::process::id()));
    std::fs::write(&fresh, settings(forwarder).to_string())?;
    std::fs::rename(fresh, &file)?;
    Ok(file)
}

fn guards(
    command: &mut Command,
    home: &Path,
    forwarder: &Forwarder,
    of_the_mac: &Path,
) -> io::Result<bool> {
    if is_ruled_by_somebody(command, of_the_mac) {
        return Ok(false);
    }
    command.env(POINTS_TO_IT, write(home, forwarder)?);
    Ok(true)
}

impl Described {
    pub fn is_guarded_from_inside(
        &self,
        command: &mut Command,
        home: &Path,
        forwarder: &Forwarder,
    ) -> bool {
        if self.settings.as_deref() != Some(OF_GEMINI) {
            return false;
        }
        let guarded = guards(command, home, forwarder, Path::new(OF_THE_MAC));
        guarded.unwrap_or_else(|error| {
            tracing::warn!(%error, "an agent goes without its hook, Usta still watches it");
            false
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::named;

    fn pointed(command: &Command) -> Option<PathBuf> {
        let mut known = command.get_envs();
        let (_, value) = known.find(|(name, _)| *name == POINTS_TO_IT)?;
        value.map(PathBuf::from)
    }

    #[test]
    fn gemini_is_told_to_ask_usta_before_it_acts() {
        let home = tempfile::tempdir().unwrap();
        let forwarder = Forwarder::at(home.path());
        let mut command = Command::new("gemini");
        let nobody = home.path().join("nobody");
        assert!(guards(&mut command, home.path(), &forwarder, &nobody).unwrap());
        let file = pointed(&command).unwrap();
        assert!(file.starts_with(home.path()));
        let written = std::fs::read_to_string(file).unwrap();
        let written: Value = serde_json::from_str(&written).unwrap();
        assert_eq!(written["security"]["disableAlwaysAllow"], true);
        let hook = &written["hooks"]["BeforeTool"][0]["hooks"][0]["command"];
        assert!(hook.as_str().unwrap().contains("guard BeforeTool"));
    }

    #[test]
    fn the_rules_of_an_organization_are_never_replaced() {
        let home = tempfile::tempdir().unwrap();
        let forwarder = Forwarder::at(home.path());
        let theirs = home.path().join("settings.json");
        std::fs::write(&theirs, "{}").unwrap();
        let mut command = Command::new("gemini");
        assert!(!guards(&mut command, home.path(), &forwarder, &theirs).unwrap());
        assert_eq!(pointed(&command), None);
        assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "{}");
        command.env(POINTS_TO_IT, "/their/own.json");
        let nobody = home.path().join("nobody");
        assert!(!guards(&mut command, home.path(), &forwarder, &nobody).unwrap());
        assert_eq!(pointed(&command), Some(PathBuf::from("/their/own.json")));
    }

    #[test]
    fn only_gemini_has_such_a_file() {
        let home = tempfile::tempdir().unwrap();
        let forwarder = Forwarder::at(home.path());
        let mut command = Command::new("antigravity");
        let other = named("antigravity").unwrap();
        assert!(!other.is_guarded_from_inside(&mut command, home.path(), &forwarder));
        assert_eq!(pointed(&command), None);
    }
}
