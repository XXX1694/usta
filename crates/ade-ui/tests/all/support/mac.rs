use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ade_bridge::readiness::Places;
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use gpui_kit::{Entity, VisualTestContext};
use tempfile::TempDir;

use super::{cockpit, frame};
use crate::script::known_to_macos;

const LONGEST: Duration = Duration::from_secs(120);
const PASSES: Duration = Duration::from_millis(500);

pub const SIGNED_OUT: &str = r#"{"loggedIn":false,"authMethod":"none"}"#;
pub const SIGNED_IN: &str =
    r#"{"loggedIn":true,"authMethod":"claude.ai","subscriptionType":"max"}"#;
pub const API_KEY: &str =
    r#"{"loggedIn":true,"authMethod":"api_key","apiKeySource":"ANTHROPIC_API_KEY"}"#;

const SHELL: &str = r#"#!/bin/sh
home="$(cd "$(dirname "$0")" && pwd)"
line="$4"
echo "asked $line" >> "$home/asked"
[ -f "$home/slow" ] && sleep 30
export HOME="$home" PATH="$home/bin:/usr/bin:/bin"
[ -f "$home/instead" ] && case "$line" in
*install.sh*|*'auth login'*|*' update'*) line=". '$home/instead'" ;;
esac
exec /bin/sh -c "$line"
"#;
const CLAUDE: &str = r#"#!/bin/sh
here="$(dirname "$0")"
case "$1" in
--version) cat "$here/version" ;;
auth) cat "$here/account"; grep -q true "$here/account" ;;
*) echo ready; exec cat ;;
esac
"#;

pub struct Mac {
    home: TempDir,
}

impl Mac {
    pub fn new() -> Self {
        let mac = Self {
            home: tempfile::tempdir().unwrap(),
        };
        mac.link("shell", &known_to_macos("shell", SHELL));
        mac
    }

    pub fn link(&self, name: &str, target: &Path) -> PathBuf {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        if !path.exists() {
            std::os::unix::fs::symlink(target, &path).unwrap();
        }
        path
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.home.path().join(name)
    }

    pub fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    pub fn install(&self, folder: &str, version: &str) -> PathBuf {
        self.write(&format!("{folder}/version"), version);
        if !self.path(&format!("{folder}/account")).exists() {
            self.account(folder, SIGNED_OUT);
        }
        let claude = known_to_macos("claude", CLAUDE);
        self.link(&format!("{folder}/claude"), &claude)
    }

    pub fn account(&self, folder: &str, status: &str) {
        self.write(&format!("{folder}/account"), status);
    }

    pub fn answers_steps_with(&self, script: &str) {
        self.write("instead", script);
    }

    pub fn is_slow(&self, slow: bool) {
        if slow {
            self.write("slow", "");
        } else {
            fs::remove_file(self.path("slow")).ok();
        }
    }

    pub fn asked(&self) -> String {
        fs::read_to_string(self.path("asked")).unwrap_or_default()
    }

    pub fn questions(&self) -> usize {
        self.asked().lines().count()
    }

    pub fn move_in(&self, shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<Cockpit> {
        cx.executor().allow_parking();
        cx.update(|_, cx| ade_ui::terminal::bind_keys(cx));
        let cockpit = cockpit(shell, cx);
        let places = Places::of_the_person(self.home.path());
        let program = self.path("shell").to_string_lossy().into_owned();
        cockpit.update(cx, |cockpit, cx| {
            cockpit
                .terminals()
                .update(cx, |terminals, _| terminals.set_shell(program));
            cockpit.look_for_claude_in(places);
        });
        cockpit
    }
}

pub fn until(
    cx: &mut VisualTestContext,
    what: &str,
    mut done: impl FnMut(&mut VisualTestContext) -> bool,
) {
    until_told(cx, what, |cx| (!done(cx)).then(String::new));
}

pub fn until_told(
    cx: &mut VisualTestContext,
    what: &str,
    mut missing: impl FnMut(&mut VisualTestContext) -> Option<String>,
) {
    let deadline = Instant::now() + LONGEST;
    loop {
        frame(cx);
        let Some(missing) = missing(cx) else {
            return;
        };
        let told = match missing.is_empty() {
            true => String::new(),
            false => format!(": {missing}"),
        };
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {what}{told}"
        );
        std::thread::sleep(Duration::from_millis(10));
        cx.executor().advance_clock(PASSES);
    }
}

pub fn passes(time: Duration, cx: &mut VisualTestContext) {
    let steps = time.as_millis() / PASSES.as_millis();
    for _ in 0..steps {
        cx.executor().advance_clock(PASSES);
        cx.run_until_parked();
    }
}
