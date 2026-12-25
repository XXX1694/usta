use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::SessionId;
use gpui_kit::{App, Context, Task};
use tokio::sync::mpsc::UnboundedSender;

use super::git::{GitView, Tracked};
use super::{Availability, Cockpit};

#[derive(Default)]
pub(super) struct StandIns {
    sessions: HashSet<SessionId>,
    ear: Option<UnboundedSender<(SessionId, String)>>,
}

impl Cockpit {
    pub fn stand_in(
        &mut self,
        sessions: impl IntoIterator<Item = SessionId>,
        ear: UnboundedSender<(SessionId, String)>,
        cx: &mut Context<Self>,
    ) {
        self.stand_ins = StandIns {
            sessions: sessions.into_iter().collect(),
            ear: Some(ear),
        };
        self.watch = std::mem::take(&mut self.watch).stand_in();
        self.codex = Availability::Found;
        cx.notify();
    }

    pub fn has_agent(&self, session: SessionId, cx: &App) -> bool {
        self.stand_ins.sessions.contains(&session)
            || self.has_a_guest(session)
            || self.terminals.read(cx).running_agent(session, cx).is_some()
    }

    pub(super) fn stand_in_hears(&self, session: SessionId, text: &str) -> bool {
        self.stand_ins.sessions.contains(&session)
            && self
                .stand_ins
                .ear
                .as_ref()
                .is_some_and(|ear| ear.send((session, text.to_owned())).is_ok())
    }

    pub fn show_git(&mut self, root: PathBuf, view: GitView, cx: &mut Context<Self>) {
        self.gits.roots.insert(
            root,
            Tracked {
                view: Some(Arc::new(view)),
                watch: None,
                loading: false,
                stale: false,
                missing: false,
                fault: None,
                first_head: None,
                _listener: Task::ready(()),
            },
        );
        cx.notify();
    }
}
