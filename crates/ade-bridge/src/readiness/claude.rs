use std::path::{Path, PathBuf};

use super::version::CliVersion;
use crate::forwarder::quote;

pub(super) const SHELL_IS_UP: &str = "usta-shell-is-up";
const HAS_CLAUDE: &str = "usta-has:claude";
const HAS_CODEX: &str = "usta-has:codex";
const HAS_ANOTHER: &str = "usta-has-another:";
const ENDS_THE_LINE: &str = "echo";
const VERSION: &str = "usta-version:";
const CONFIG: &str = "usta-config:";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Installed {
    pub version: Option<CliVersion>,
    pub aside: Option<PathBuf>,
}

impl Installed {
    pub fn program(&self) -> String {
        program(self.aside.as_deref())
    }
}

fn program(aside: Option<&Path>) -> String {
    let Some(path) = aside else {
        return "claude".to_owned();
    };
    written(path, std::env::home_dir().as_deref())
}

fn written(path: &Path, home: Option<&Path>) -> String {
    let whole = path.to_string_lossy();
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "/._-".contains(letter);
    if !whole.chars().all(plain) {
        return quote(&whole);
    }
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(inside) => format!("~/{}", inside.display()),
        None => whole.into_owned(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Silence {
    Shell,
    Claude,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ClaudeCode {
    #[default]
    Checking,
    Found(Installed),
    Outdated(Installed),
    Broken,
    Missing,
    Silent(Silence),
}

impl ClaudeCode {
    pub fn installed(&self) -> Option<&Installed> {
        match self {
            ClaudeCode::Found(installed) | ClaudeCode::Outdated(installed) => Some(installed),
            _ => None,
        }
    }

    pub fn is_known(&self) -> bool {
        !matches!(self, ClaudeCode::Checking | ClaudeCode::Silent(_))
    }

    fn of(version: Option<CliVersion>, aside: Option<&Path>) -> Self {
        let installed = Installed {
            version,
            aside: aside.map(Path::to_owned),
        };
        if version.is_some_and(|version| version < CliVersion::TELLS_WHAT_IT_SAYS) {
            ClaudeCode::Outdated(installed)
        } else {
            ClaudeCode::Found(installed)
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Programs {
    pub claude: ClaudeCode,
    pub codex: Option<bool>,
    pub others: Option<Vec<String>>,
    pub config: Option<PathBuf>,
}

pub fn programs_question(aside: Option<&Path>) -> String {
    let version = |program: &str| format!("{program} --version 2>/dev/null | sed 's/^/{VERSION}/'");
    let on_path = "command -v claude >/dev/null 2>&1";
    let mut steps = vec![
        format!("echo {SHELL_IS_UP}"),
        format!("[ -n \"$CLAUDE_CONFIG_DIR\" ] && echo \"{CONFIG}$CLAUDE_CONFIG_DIR\""),
        "unalias claude 2>/dev/null".to_owned(),
        "unset -f claude 2>/dev/null".to_owned(),
        format!("command -v codex >/dev/null 2>&1 && echo {HAS_CODEX}"),
        format!("{on_path} && echo {HAS_CLAUDE}"),
        format!("{on_path} && {}", version("command claude")),
    ];
    if aside.is_some() {
        steps.push(format!("{on_path} || {}", version(&program(aside))));
    }
    steps.join("; ")
}

pub fn asking_for_others(question: String, names: &[&str]) -> String {
    let steps = names.iter().map(|name| {
        let name = quote(name);
        format!("command -v {name} >/dev/null 2>&1 && echo {HAS_ANOTHER}{name}")
    });
    [question, ENDS_THE_LINE.to_owned()]
        .into_iter()
        .chain(steps)
        .collect::<Vec<_>>()
        .join("; ")
}

fn others(said: &[String]) -> Vec<String> {
    let named = said
        .iter()
        .filter_map(|line| line.strip_prefix(HAS_ANOTHER));
    named.map(str::to_owned).collect()
}

pub fn read_programs(said: &[String], finished: bool, aside: Option<&Path>) -> Programs {
    let says = |mark: &str| said.iter().any(|line| line == mark);
    let config = said
        .iter()
        .find_map(|line| line.strip_prefix(CONFIG))
        .map(|folder| crate::greeting::config_in(Path::new(folder)));
    if !finished && !says(SHELL_IS_UP) {
        return Programs {
            claude: ClaudeCode::Silent(Silence::Shell),
            codex: None,
            others: None,
            config,
        };
    }
    let told: Vec<&str> = said
        .iter()
        .filter_map(|line| line.strip_prefix(VERSION))
        .map(str::trim)
        .filter(|told| !told.is_empty())
        .collect();
    let version = told.iter().find_map(|told| CliVersion::parse(told));
    let on_path = says(HAS_CLAUDE);
    let aside = aside.filter(|_| !on_path);
    let claude = if !on_path && aside.is_none() {
        ClaudeCode::Missing
    } else if told.is_empty() && !finished {
        ClaudeCode::Silent(Silence::Claude)
    } else if told.is_empty() {
        ClaudeCode::Broken
    } else {
        ClaudeCode::of(version, aside)
    };
    Programs {
        claude,
        codex: Some(says(HAS_CODEX)),
        others: Some(others(said)),
        config,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASIDE: &str = "/Users/someone/.local/bin/claude";

    fn read(said: &[&str], finished: bool, aside: Option<&str>) -> ClaudeCode {
        let said: Vec<String> = said.iter().map(|line| (*line).to_owned()).collect();
        read_programs(&said, finished, aside.map(Path::new)).claude
    }

    fn installed(version: [u32; 3], aside: Option<&str>) -> Installed {
        let [major, minor, patch] = version;
        Installed {
            version: Some(CliVersion::new(major, minor, patch)),
            aside: aside.map(PathBuf::from),
        }
    }

    #[test]
    fn a_settings_folder_named_by_the_shell_is_heard() {
        assert!(programs_question(None).contains("usta-config:$CLAUDE_CONFIG_DIR"));
        let said = |lines: &[&str]| {
            let said: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
            read_programs(&said, true, None).config
        };
        assert_eq!(said(&[SHELL_IS_UP]), None);
        assert_eq!(
            said(&[SHELL_IS_UP, "usta-config:/Users/someone/my claude"]),
            Some(PathBuf::from("/Users/someone/my claude/.claude.json"))
        );
    }

    #[test]
    fn claude_on_the_path_is_found_with_its_version() {
        let said = [
            SHELL_IS_UP,
            HAS_CLAUDE,
            "usta-version:2.1.357 (Claude Code)",
        ];
        let known = read(&said, true, Some(ASIDE));
        assert_eq!(known, ClaudeCode::Found(installed([2, 1, 357], None)));
        assert_eq!(known.installed().unwrap().program(), "claude");
    }

    #[test]
    fn claude_that_the_shell_does_not_see_is_used_where_it_is() {
        let said = [SHELL_IS_UP, "usta-version:2.1.357 (Claude Code)"];
        let known = read(&said, true, Some(ASIDE));
        assert_eq!(
            known,
            ClaudeCode::Found(installed([2, 1, 357], Some(ASIDE)))
        );
        assert_eq!(known.installed().unwrap().program(), ASIDE);
        let spaced = installed([2, 1, 357], Some("/Volumes/My disk/claude"));
        assert_eq!(spaced.program(), "'/Volumes/My disk/claude'");
    }

    #[test]
    fn a_place_in_the_home_folder_is_written_short_unless_it_needs_quotes() {
        let home = Some(Path::new("/Users/someone"));
        assert_eq!(written(Path::new(ASIDE), home), "~/.local/bin/claude");
        let brewed = Path::new("/opt/homebrew/bin/claude");
        assert_eq!(written(brewed, home), "/opt/homebrew/bin/claude");
        let spaced = Path::new("/Users/some one/.local/bin/claude");
        assert_eq!(
            written(spaced, Some(Path::new("/Users/some one"))),
            "'/Users/some one/.local/bin/claude'"
        );
    }

    #[test]
    fn nowhere_to_be_found_is_missing() {
        assert_eq!(read(&[SHELL_IS_UP], true, None), ClaudeCode::Missing);
        assert_eq!(read(&[SHELL_IS_UP], false, None), ClaudeCode::Missing);
    }

    #[test]
    fn a_version_from_before_the_chat_could_read_it_is_too_old() {
        for (told, old) in [
            ("2.0.14", true),
            ("2.1.151", true),
            ("2.1.152", false),
            ("3.0.0", false),
        ] {
            let version = format!("{VERSION}{told} (Claude Code)");
            let known = read(&[SHELL_IS_UP, HAS_CLAUDE, &version], true, None);
            assert_eq!(matches!(known, ClaudeCode::Outdated(_)), old, "{told}");
            assert!(known.installed().is_some());
        }
    }

    #[test]
    fn claude_that_says_nothing_is_broken_and_a_slow_one_is_not() {
        let said = [SHELL_IS_UP, HAS_CLAUDE];
        assert_eq!(read(&said, true, None), ClaudeCode::Broken);
        assert_eq!(read(&[SHELL_IS_UP], true, Some(ASIDE)), ClaudeCode::Broken);
        assert_eq!(
            read(&said, false, None),
            ClaudeCode::Silent(Silence::Claude)
        );
    }

    #[test]
    fn words_that_are_not_a_version_block_nobody() {
        let said = [SHELL_IS_UP, HAS_CLAUDE, "usta-version:built from source"];
        assert_eq!(
            read(&said, true, None),
            ClaudeCode::Found(Installed::default())
        );
    }

    #[test]
    fn a_shell_that_did_not_come_up_is_not_a_missing_program() {
        assert_eq!(read(&[], false, None), ClaudeCode::Silent(Silence::Shell));
        assert_eq!(
            read(&["Last login: today"], false, Some(ASIDE)),
            ClaudeCode::Silent(Silence::Shell)
        );
        assert!(!ClaudeCode::Silent(Silence::Shell).is_known());
    }

    #[test]
    fn other_agents_are_known_by_the_names_that_were_asked_for() {
        let question = asking_for_others("echo up".to_owned(), &["gemini", "agy"]);
        assert!(question.starts_with("echo up; echo; command -v 'gemini'"));
        let said = [SHELL_IS_UP, "usta-has-another:agy"].map(str::to_owned);
        let known = read_programs(&said, true, None).others;
        assert_eq!(known, Some(vec!["agy".to_owned()]));
        assert_eq!(read_programs(&[], false, None).others, None);
    }

    #[test]
    fn a_version_without_an_end_of_line_hides_no_other_agent() {
        let version = format!("echo {SHELL_IS_UP}; printf '{VERSION}2.1.357 (Claude Code)'");
        let question = asking_for_others(version, &["sh", "nobody-has-this"]);
        let shell = std::process::Command::new("/bin/sh")
            .args(["-c", &question])
            .output()
            .unwrap();
        let said = String::from_utf8(shell.stdout).unwrap();
        let said: Vec<String> = said.lines().map(str::to_owned).collect();
        let others = read_programs(&said, true, None).others;
        assert_eq!(others, Some(vec!["sh".to_owned()]), "{said:?}");
    }

    #[test]
    fn codex_is_known_once_the_shell_is_up() {
        let said = |lines: &[&str]| {
            let lines: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
            read_programs(&lines, true, None).codex
        };
        assert_eq!(said(&[SHELL_IS_UP, HAS_CODEX]), Some(true));
        assert_eq!(said(&[SHELL_IS_UP]), Some(false));
    }
}
