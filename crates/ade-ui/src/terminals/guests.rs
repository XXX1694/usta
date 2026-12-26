use ade_core::{AgentKind, GuestStart, TaskSession};
use ade_host::launch::{NightPhone, OF_THE_SESSION};
use ade_terminal::Command;
use gpui_kit::App;

use super::agents::Origin;
use super::{Launch, Terminals};

impl Terminals {
    pub(crate) fn guest_start(
        &self,
        session: &TaskSession,
        conversation: Option<String>,
        cx: &App,
    ) -> Option<GuestStart> {
        let guest = session.guest.clone()?;
        let launch = Launch {
            origin: Origin::Agent {
                kind: AgentKind::Acp,
                resumed: None,
            },
            command: Command::login_shell(self.shell()),
            directory: session.project_root.clone(),
        };
        let folder = session.project_root.clone();
        let tools = self
            .outfit(folder.clone(), NightPhone::default(), cx)
            .kit
            .tools;
        let id = session.id.to_string();
        Some(GuestStart {
            guest,
            folder,
            shell: self.shell().into(),
            conversation,
            tools: tools.map(|tools| tools.config.replace(OF_THE_SESSION, &id)),
            env: self.options(session.id, &launch).env,
        })
    }
}
