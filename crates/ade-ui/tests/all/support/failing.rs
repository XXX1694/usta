use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{Bridge, Forwarder, Installer};
use ade_core::{EventBus, PermissionMode, Project, SessionId, TaskSession, Trouble};
use ade_ui::Shell;
use ade_ui::cockpit::{Choices, Cockpit};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use super::mac::{Mac, SIGNED_IN};
use super::{agent_screen, frame, later, open_on, wait_and_tell, wait_until};
use crate::script::known_to_macos;

pub const CONVERSATION: &str = "5f0c2d0e-8a57-4f0e-9a43-6d1b2f1f7c11";

const HELPERS: &str = r#"#!/bin/sh
stage="$(dirname "$0")"
case "$1" in
--version) cat "$stage/version"; exit 0 ;;
auth) cat "$stage/account"; grep -q true "$stage/account"; exit $? ;;
esac
printf '%s\n' "$(printf '%s' "$*" | tr '\n' ' ')" >> "$stage/runs"
hook="$(cat "$stage/hook")"
tell() {
    printf '{"session_id":"CONVERSATION","cwd":"%s","permission_mode":"default","hook_event_name":"%s"%s}' \
        "$PWD" "$1" "$2" | /bin/sh "$hook" notify "$1"
}
start() { tell SessionStart ',"source":"startup"'; echo ready; }
hear() { IFS= read -r said || exit 0; printf '%s\n' "$said" | cat -v >> "$stage/typed"; }
prompt() { tell UserPromptSubmit ",\"prompt\":\"$(printf '%s' "$said" | tr -d '\033')\""; }
fail() { tell StopFailure ",\"error\":\"$1\",\"last_assistant_message\":\"$2\""; }
answer() { tell Stop ",\"stop_hook_active\":false,\"last_assistant_message\":\"$1\""; }
limits() {
    printf '{"session_id":"x","rate_limits":{"five_hour":{"used_percentage":100,"resets_at":%s}}}' \
        "$(($(date +%s) + $1))" | /bin/sh "$hook" status >/dev/null
}
rest() { exec cat > /dev/null; }
. "$stage/scene"
"#;

pub struct Stage {
    pub mac: Mac,
    pub folder: TempDir,
    pub bus: EventBus,
    home: TempDir,
    bridge: Bridge,
    _runtime: tokio::runtime::Runtime,
}

impl Stage {
    pub fn new(scene: &str) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let home = tempfile::tempdir().unwrap();
        let bus = EventBus::new(1024);
        let bridge = runtime
            .block_on(Bridge::start(home.path(), bus.clone()))
            .unwrap();
        let mac = Mac::new();
        let stand_in = HELPERS.replace("CONVERSATION", CONVERSATION);
        mac.link("bin/claude", &known_to_macos("failing", &stand_in));
        mac.write("bin/version", "2.1.357 (Claude Code)\n");
        mac.account("bin", SIGNED_IN);
        let hook = Forwarder::at(home.path()).script;
        mac.write("bin/hook", &hook.to_string_lossy());
        let stage = Self {
            mac,
            folder: tempfile::tempdir().unwrap(),
            bus,
            home,
            bridge,
            _runtime: runtime,
        };
        stage.plays(scene);
        stage
    }

    pub fn installer(&self) -> Installer {
        self.bridge.installer()
    }

    pub fn plays(&self, scene: &str) {
        self.mac.write("bin/scene", scene);
    }

    fn told(&self, name: &str) -> String {
        std::fs::read_to_string(self.mac.path(&format!("bin/{name}"))).unwrap_or_default()
    }

    pub fn typed(&self) -> Vec<String> {
        self.told("typed").lines().map(str::to_owned).collect()
    }

    pub fn runs(&self) -> Vec<String> {
        self.told("runs").lines().map(str::to_owned).collect()
    }

    pub fn config(&self, trusted: bool) -> PathBuf {
        let root = std::fs::canonicalize(self.folder.path()).unwrap();
        let projects = match trusted {
            true => {
                serde_json::json!({ root.to_string_lossy(): { "hasTrustDialogAccepted": true } })
            }
            false => serde_json::json!({}),
        };
        let known = serde_json::json!({ "hasCompletedOnboarding": true, "projects": projects });
        self.settings(&known.to_string())
    }

    pub fn settings(&self, text: &str) -> PathBuf {
        let file = self.home.path().join("claude.json");
        std::fs::write(&file, text).unwrap();
        file
    }

    pub fn opens<'a>(&self, cx: &'a mut TestAppContext) -> (Desk, &'a mut VisualTestContext) {
        let (shell, cx) = open_on(cx, &self.bus);
        let cockpit = self.mac.move_in(&shell, cx);
        (Desk { shell, cockpit }, cx)
    }
}

pub struct Desk {
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
}

impl Desk {
    pub fn begins(&self, folder: &Path, cx: &mut VisualTestContext) -> SessionId {
        let id = cx.update(|window, cx| {
            self.cockpit.update(cx, |cockpit, cx| {
                let project = cockpit.register_project(Project::new("harbor_app", folder), cx);
                let choices = Choices::default().with_mode(PermissionMode::Default);
                cockpit.start_session(project, choices, window, cx)
            })
        });
        frame(cx);
        id.unwrap()
    }

    pub fn is_ready(&self, id: SessionId, cx: &mut VisualTestContext) {
        wait_and_tell(cx, "claude to be heard", |cx| {
            let screen = agent_screen(&self.shell, id, cx);
            let heard = self.session(id, cx).heard_at;
            let is_ready = screen.contains("ready") && heard.is_some();
            (!is_ready).then(|| format!("heard at {heard:?}, on the screen {screen:?}"))
        });
    }

    pub fn session(&self, id: SessionId, cx: &mut VisualTestContext) -> TaskSession {
        self.cockpit.read_with(cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        })
    }

    pub fn trouble(&self, id: SessionId, cx: &mut VisualTestContext) -> Option<Trouble> {
        self.session(id, cx).trouble
    }

    pub fn is_in_trouble(&self, id: SessionId, cx: &mut VisualTestContext) -> Trouble {
        wait_until(cx, "the trouble", |cx| self.trouble(id, cx).is_some());
        frame(cx);
        self.trouble(id, cx).unwrap()
    }

    pub fn says(&self, text: &str, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            window.click(ids::COMPOSER, cx);
            window.input(text, cx);
            window.press("enter", cx);
        });
        later(cx);
        frame(cx);
    }
}

pub fn shows(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

pub fn headline(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        window
            .try_find(ids::SESSION_NOTICE_SIGN)
            .and_then(|sign| sign.label().map(str::to_owned))
            .unwrap_or_default()
    })
}

pub fn offers(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        window
            .try_find(ids::SESSION_NOTICE_MAIN)
            .and_then(|main| main.label().map(str::to_owned))
            .unwrap_or_default()
    })
}

pub fn presses(id: &'static str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.click(id, cx));
    later(cx);
    frame(cx);
}

pub fn probe(answers: Arc<std::sync::atomic::AtomicBool>) -> ade_ui::cockpit::Probe {
    Arc::new(move || answers.load(std::sync::atomic::Ordering::SeqCst))
}
