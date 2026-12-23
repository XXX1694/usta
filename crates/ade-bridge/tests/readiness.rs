#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_bridge::readiness::{
    Account, ClaudeCode, CliVersion, Installed, Method, Places, Programs, account_question,
    programs_question, read_account, read_programs,
};
use tempfile::TempDir;

const PATIENCE: Duration = Duration::from_secs(20);
const SHELLS: [&str; 3] = ["/bin/sh", "/bin/bash", "/bin/zsh"];
const SIGNED_OUT: &str = r#"{"loggedIn":false,"authMethod":"none"}"#;
const SIGNED_IN: &str =
    r#"{"loggedIn":true,"authMethod":"claude.ai","subscriptionType":"pro","email":"a@b.c"}"#;

struct Mac {
    home: TempDir,
}

fn known_to_macos(script: &str) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    script.hash(&mut hasher);
    let folder = std::env::temp_dir().join("usta-stand-ins");
    let kept = folder.join(format!("program-{:x}", hasher.finish()));
    if !kept.exists() {
        fs::create_dir_all(&folder).unwrap();
        let new = tempfile::NamedTempFile::new_in(&folder).unwrap();
        fs::write(new.path(), script).unwrap();
        fs::set_permissions(new.path(), fs::Permissions::from_mode(0o755)).unwrap();
        new.persist(&kept).unwrap();
    }
    kept
}

impl Mac {
    fn new() -> Self {
        Self {
            home: tempfile::tempdir().unwrap(),
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.home.path().join(name)
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn program(&self, name: &str, script: &str) -> PathBuf {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::remove_file(&path).ok();
        std::os::unix::fs::symlink(known_to_macos(script), &path).unwrap();
        path
    }

    fn install(&self, folder: &str, version: &str, account: &str, code: i32) -> PathBuf {
        let script = format!(
            "#!/bin/sh\ncase \"$1\" in\n--version) echo '{version}' ;;\n\
             auth) echo '{account}'; exit {code} ;;\nesac\n"
        );
        self.program(&format!("{folder}/claude"), &script)
    }

    fn shell(&self, program: &str, startup: &str) -> String {
        for name in [".zshrc", ".bashrc", ".bash_profile", ".profile"] {
            self.write(name, startup);
        }
        let script = format!(
            "#!/bin/sh\nhome=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\n\
             exec /usr/bin/env -i HOME=\"$home\" PATH=\"$home/bin:/usr/bin:/bin\" \
             {program} -l -i -c \"$4\"\n"
        );
        self.program("shell", &script)
            .to_string_lossy()
            .into_owned()
    }

    fn programs(&self, shell: &str) -> Programs {
        let aside = Places::of_the_person(self.home.path()).find();
        let question = programs_question(aside.as_deref());
        let answer = ade_terminal::ask(shell, &question, PATIENCE).unwrap();
        read_programs(&answer.lines, answer.finished, aside.as_deref())
    }

    fn account(&self, shell: &str, claude: &Installed) -> Account {
        let question = account_question(claude).unwrap();
        let answer = ade_terminal::ask(shell, &question, PATIENCE).unwrap();
        read_account(&answer.lines, answer.finished, ade_core::time::now())
    }
}

fn found(aside: Option<&Path>) -> Installed {
    Installed {
        version: Some(CliVersion::new(2, 1, 357)),
        aside: aside.map(Path::to_owned),
    }
}

#[test]
fn every_shell_of_a_mac_finds_what_is_on_its_path() {
    for program in SHELLS {
        let mac = Mac::new();
        let shell = mac.shell(program, "echo Welcome back");
        assert_eq!(
            mac.programs(&shell),
            Programs {
                claude: ClaudeCode::Missing,
                codex: Some(false),
                config: None,
            },
            "{program}"
        );
        mac.install("bin", "2.1.357 (Claude Code)", SIGNED_IN, 0);
        mac.program("bin/codex", "#!/bin/sh\n");
        assert_eq!(
            mac.programs(&shell),
            Programs {
                claude: ClaudeCode::Found(found(None)),
                codex: Some(true),
                config: None,
            },
            "{program}"
        );
    }
}

#[test]
fn an_install_that_the_shell_does_not_see_is_found_where_the_installer_put_it() {
    for program in SHELLS {
        let mac = Mac::new();
        let shell = mac.shell(program, "");
        let aside = mac.install(".local/bin", "2.1.357 (Claude Code)", SIGNED_OUT, 1);
        let claude = found(Some(&aside));
        assert_eq!(
            mac.programs(&shell).claude,
            ClaudeCode::Found(claude.clone()),
            "{program}"
        );
        assert_eq!(mac.account(&shell, &claude), Account::SignedOut);
    }
}

#[test]
fn an_alias_or_a_function_is_not_a_program_that_can_be_started() {
    for program in ["/bin/bash", "/bin/zsh"] {
        let mac = Mac::new();
        let shell = mac.shell(
            program,
            "claude() { echo 9.9.9; }\nalias claude='echo 9.9.9'",
        );
        assert_eq!(
            mac.programs(&shell).claude,
            ClaudeCode::Missing,
            "{program}"
        );
        mac.install("bin", "2.1.357 (Claude Code)", SIGNED_IN, 0);
        assert_eq!(
            mac.programs(&shell).claude,
            ClaudeCode::Found(found(None)),
            "{program}"
        );
    }
}

#[test]
fn a_program_that_does_not_run_is_broken() {
    let mac = Mac::new();
    let shell = mac.shell("/bin/zsh", "");
    mac.program("bin/claude", "#!/bin/sh\nexit 1\n");
    assert_eq!(mac.programs(&shell).claude, ClaudeCode::Broken);
}

#[test]
fn the_account_comes_from_claude_code_itself() {
    for program in SHELLS {
        let mac = Mac::new();
        let shell = mac.shell(program, "");
        mac.install("bin", "2.1.357", SIGNED_OUT, 1);
        assert_eq!(mac.account(&shell, &found(None)), Account::SignedOut);
        mac.install("bin", "2.1.357", SIGNED_IN, 0);
        let plan = Method::Subscription(Some("pro".to_owned()));
        assert_eq!(
            mac.account(&shell, &found(None)),
            Account::SignedIn(plan),
            "{program}"
        );
    }
}

#[test]
fn a_gateway_token_in_the_shell_or_in_the_settings_is_an_account() {
    for (startup, settings) in [
        ("export ANTHROPIC_AUTH_TOKEN=secret", "{}"),
        ("", r#"{"env":{"ANTHROPIC_AUTH_TOKEN":"secret"}}"#),
    ] {
        let mac = Mac::new();
        let shell = mac.shell("/bin/zsh", startup);
        mac.install("bin", "2.1.357", SIGNED_OUT, 1);
        mac.write(".claude/settings.json", settings);
        assert_eq!(
            mac.account(&shell, &found(None)),
            Account::SignedIn(Method::Gateway)
        );
        let question = account_question(&found(None)).unwrap();
        let answer = ade_terminal::ask(&shell, &question, PATIENCE).unwrap();
        assert!(!answer.lines.iter().any(|line| line.contains("secret")));
    }
}
