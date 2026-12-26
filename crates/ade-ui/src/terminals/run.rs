use std::path::Path;

use ade_core::SessionId;
use ade_terminal::Command;
use gpui_kit::{App, Context, Window};

use super::agents::Origin;
use super::{Launch, TabId, TerminalTab, Terminals};

pub use ade_host::launch::SETUP_TAB;

pub const RUN_TAB: &str = "Run";
pub const PUSH_TAB: &str = "Push";
pub const AGENT_TAB: &str = "Agent";
pub const SERVICES_TAB: &str = "Services";
pub const SERVICE_SHELL_TAB: &str = "Service";

impl Terminals {
    pub fn named(&self, session: SessionId, name: &str) -> Option<&TerminalTab> {
        self.tabs(session)
            .iter()
            .find(|tab| !tab.agent && tab.name == name)
    }

    pub fn is_running_named(&self, session: SessionId, name: &str, cx: &App) -> bool {
        self.named(session, name)
            .is_some_and(|tab| tab.view.read(cx).is_running())
    }

    pub fn run_line(
        &mut self,
        session: SessionId,
        directory: &Path,
        name: &'static str,
        line: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let launch = Launch {
            origin: Origin::Line(name),
            command: Command::in_login_shell(self.shell.clone(), line),
            directory: directory.to_path_buf(),
        };
        let Some(tab) = self.named(session, name).map(|tab| tab.id) else {
            return self.open(session, launch, false, window, cx);
        };
        self.relaunch(session, tab, launch);
        self.restart(session, tab, window, cx);
        tab
    }

    pub fn stop_named(&mut self, session: SessionId, name: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.named(session, name).map(|tab| tab.id) {
            self.close(session, tab, cx);
        }
    }
}
