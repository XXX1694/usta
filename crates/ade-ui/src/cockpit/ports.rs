use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::SessionId;
use ade_git::Lent;
use ade_project::on_port;
use gpui_kit::{AppContext as _, Context, Window};

use super::Cockpit;
use super::door::door_of;
use crate::terminals::RUN_TAB;

const UNTIL_ITS_OWN_IS_GONE: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct Ports {
    lent: HashMap<PathBuf, Lent>,
    asked: HashSet<SessionId>,
    lender: Option<Arc<dyn ade_git::Ports>>,
}

impl Cockpit {
    pub fn use_ports(&mut self, lender: Arc<dyn ade_git::Ports>) {
        self.ports.lender = Some(lender);
    }

    pub(super) fn lender(&self) -> Option<Arc<dyn ade_git::Ports>> {
        let (pen, store) = (self.pen.as_ref()?, self.store.as_ref()?);
        let own = self.ports.lender.clone();
        Some(own.unwrap_or_else(|| pen.ports(store)))
    }

    pub(super) fn copy_of(&self, session: SessionId) -> Option<&Path> {
        let session = self.state.session(session)?;
        session.slot.map(|_| session.project_root.as_path())
    }

    pub(crate) fn port_of(&self, session: SessionId) -> Option<Lent> {
        self.ports.lent.get(self.copy_of(session)?).copied()
    }

    pub(crate) fn left_a_taken_port(&self, session: SessionId) -> Option<(u16, u16)> {
        let lent = self.port_of(session)?;
        let page = self.preview_address(session)?;
        let is_there = on_port(&page, lent.first).as_ref() == Some(&page);
        lent.instead_of
            .filter(|_| is_there)
            .map(|taken| (taken, lent.first))
    }

    pub(crate) fn place_of_the_page(&self, session: SessionId) -> Option<String> {
        self.port_of(session)?;
        let (host, port) = door_of(&self.preview_address(session)?)?;
        Some(format!("{host}:{port}"))
    }

    pub(crate) fn door_of_the_page(&self, session: SessionId) -> Option<(String, u16)> {
        door_of(&self.preview_address(session)?)
    }

    pub(super) fn is_asking_for_its_port(&self, session: SessionId) -> bool {
        self.ports.asked.contains(&session)
    }

    pub(super) fn needs_no_port(&mut self, session: SessionId) {
        self.ports.asked.remove(&session);
    }

    pub(super) fn lends(&mut self, copy: &Path, lent: Lent, cx: &mut Context<Self>) {
        self.ports.lent.insert(copy.to_owned(), lent);
        self.terminals.update(cx, |terminals, _| {
            terminals.lend_port(copy, lent.first);
        });
        cx.notify();
    }

    pub(super) fn read_the_ports(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let read = cx.background_spawn(async move { store.ports_lent() });
        cx.spawn(async move |this, cx| {
            let lent = match read.await {
                Ok(lent) => lent,
                Err(error) => {
                    tracing::warn!(%error, "the ports of the worktrees were not read");
                    return;
                }
            };
            this.update(cx, |this, cx| {
                for (first, copy) in lent {
                    if !this.ports.lent.contains_key(&copy) {
                        let instead_of = None;
                        this.lends(&copy, Lent { first, instead_of }, cx);
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn runs_on_its_port(
        &mut self,
        session: SessionId,
        line: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let copy = self.copy_of(session).map(Path::to_path_buf);
        let (Some(copy), Some(ports)) = (copy, self.lender()) else {
            return false;
        };
        if self.is_asking_for_its_port(session) {
            return true;
        }
        self.terminals.update(cx, |terminals, cx| {
            if terminals.is_running_named(session, RUN_TAB, cx) {
                terminals.stop_named(session, RUN_TAB, cx);
            }
        });
        self.ports.asked.insert(session);
        let line = line.to_owned();
        let asked = copy.clone();
        let lent = cx.background_spawn(async move {
            ade_git::port_to_run(&*ports, &asked, UNTIL_ITS_OWN_IS_GONE)
        });
        cx.spawn_in(window, async move |this, cx| {
            let lent = lent.await;
            this.update_in(cx, |this, window, cx| {
                if !this.ports.asked.remove(&session) {
                    return;
                }
                match lent {
                    Ok(Some(lent)) => this.lends(&copy, lent, cx),
                    Ok(None) => tracing::warn!("no port is free for the worktree"),
                    Err(error) => tracing::warn!(%error, "the worktree got no port"),
                }
                this.run_named(session, RUN_TAB, Some(line), window, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }
}
