use ade_core::TaskSession;
use ade_services::Server;
use ade_terminal::Command;
use gpui_kit::{Context, Window};

use super::agents::Origin;
use super::{Launch, TabId, TerminalTab, Terminals};

impl Terminals {
    pub fn open_server(
        &mut self,
        session: &TaskSession,
        server: &Server,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> TabId {
        let launch = Launch {
            origin: Origin::Server(server.name.clone()),
            command: Command::in_login_shell(self.shell.clone(), server.line()),
            directory: session.project_root.clone(),
        };
        self.open(session.id, launch, true, window, cx)
    }
}

impl TerminalTab {
    pub fn is_a_server(&self) -> bool {
        matches!(self.launch.origin, Origin::Server(_))
    }
}
