use std::path::PathBuf;
use std::sync::Arc;

use ade_services::Servers;
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::{Cockpit, PanelTab};
use crate::closed::Part;

#[derive(Default)]
pub(super) struct Ssh {
    home: Option<PathBuf>,
    known: Arc<Servers>,
    _reads: Option<Task<()>>,
}

impl Cockpit {
    pub fn may_read_servers(&mut self, home: PathBuf, cx: &mut Context<Self>) {
        self.ssh.home = Some(home);
        self.look_for_servers(cx);
    }

    pub fn servers_known(&self) -> &Arc<Servers> {
        &self.ssh.known
    }

    pub fn look_for_servers(&mut self, cx: &mut Context<Self>) {
        let Some(home) = self.ssh.home.clone().filter(|_| Part::Links.is_open()) else {
            return;
        };
        let reads = cx.background_spawn(async move { Servers::of(&home) });
        self.ssh._reads = Some(cx.spawn(async move |this, cx| {
            let found = reads.await;
            let _ = this.update(cx, |this, cx| {
                if *this.ssh.known != found {
                    this.ssh.known = Arc::new(found);
                    cx.notify();
                }
            });
        }));
    }

    pub fn open_a_server(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut servers = self.ssh.known.servers.iter();
        let server = servers.find(|server| server.name == name).cloned();
        let (Some(server), Some(session)) = (server, self.session_of_the_panel().cloned()) else {
            return;
        };
        self.show_panel_of(session.id, PanelTab::Terminal, cx);
        self.terminals.update(cx, |terminals, cx| {
            terminals.open_server(&session, &server, window, cx);
        });
    }
}
