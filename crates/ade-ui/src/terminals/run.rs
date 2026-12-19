use std::path::Path;

use ade_core::SessionId;
use ade_terminal::Command;
use gpui_kit::{App, Context, Window};

use super::{Start, TabId, TerminalTab, Terminals};

pub const RUN_TAB: &str = "Run";
pub const SETUP_TAB: &str = "Setup";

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
        let command = Command::in_login_shell(self.shell.clone(), line);
        let Some(tab) = self.named(session, name).map(|tab| tab.id) else {
            let start = Start {
                name,
                agent: false,
                front: false,
                command,
                directory: directory.to_path_buf(),
            };
            return self.open(session, start, window, cx);
        };
        if let Some(known) = self
            .docks
            .get_mut(&session)
            .and_then(|dock| dock.tabs.iter_mut().find(|known| known.id == tab))
        {
            known.command = command;
            known.directory = directory.to_path_buf();
        }
        self.restart(session, tab, window, cx);
        tab
    }

    pub fn stop_named(&mut self, session: SessionId, name: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.named(session, name).map(|tab| tab.id) {
            self.close(session, tab, cx);
        }
    }
}
