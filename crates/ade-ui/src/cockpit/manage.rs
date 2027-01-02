use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, GuestWish, SessionChange, SessionId, StoreAsk, TaskSession};
use ade_words::{self as say, Told};
use gpui_kit::{App, AppContext as _, Context};

use super::{CenterView, Change, Cockpit, Trouble};
use crate::storage::rested;

const NAME_LIMIT: usize = 72;

pub fn given_name(typed: &str) -> Option<String> {
    let line = typed.lines().map(str::trim).find(|line| !line.is_empty())?;
    let kept: String = line.chars().take(NAME_LIMIT).collect();
    Some(kept.trim_end().to_owned())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ending {
    pub working: bool,
    pub terminals: usize,
    pub queued: usize,
}

impl Cockpit {
    pub fn pinned(&self) -> &[SessionId] {
        &self.pinned
    }

    pub fn is_pinned(&self, id: SessionId) -> bool {
        self.pinned.contains(&id)
    }

    pub fn toggle_pin(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.hold(id, cx);
        match self.pinned.iter().position(|pinned| *pinned == id) {
            Some(at) => {
                self.pinned.remove(at);
            }
            None => self.pinned.push(id),
        }
        self.follow_earlier(cx);
        cx.notify();
    }

    pub fn is_running(&self, id: SessionId, cx: &App) -> bool {
        self.state
            .session(id)
            .is_some_and(|known| known.is_active())
            || self.terminals.read(cx).running_in(id, cx) > 0
    }

    pub fn ending(&self, id: SessionId, cx: &App) -> Ending {
        Ending {
            working: self.state.session(id).is_some_and(|session| {
                matches!(
                    session.agent_status,
                    AgentStatus::Working | AgentStatus::NeedsYou
                )
            }),
            terminals: self.terminals.read(cx).running_in(id, cx),
            queued: self.queued_for(id),
        }
    }

    pub fn end_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if !self.is_running(id, cx) {
            return;
        }
        self.ends_what_runs_in(id, cx);
        self.settle_with(id, AgentStatus::Done, Told::EndedInUsta, None, cx);
        cx.notify();
    }

    pub(crate) fn lets_go_of_the_agent(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.change(id, &SessionChange::LetGo, cx);
        self.ends_what_runs_in(id, cx);
        cx.notify();
    }

    fn ends_what_runs_in(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.terminals
            .update(cx, |terminals, cx| terminals.forget(id, cx));
        self.wishes(id, GuestWish::Close);
        self.links.forget(id);
        self.release_device(id, cx);
    }

    pub fn rename_session(&mut self, id: SessionId, typed: &str, cx: &mut Context<Self>) -> bool {
        let Some(name) = given_name(typed) else {
            return false;
        };
        let unchanged = self
            .known_session(id)
            .is_none_or(|session| session.title == name);
        if unchanged {
            return false;
        }
        self.remark(id, |session| session.rename(name), cx)
    }

    pub fn archive_session(&mut self, id: SessionId, archived: bool, cx: &mut Context<Self>) {
        if archived && self.is_running(id, cx) {
            return;
        }
        if archived {
            self.pinned.retain(|pinned| *pinned != id);
            let is_in_front = self.shown_session() == Some(id);
            let is_beside_the_code = self.view == CenterView::Code && self.selected == Some(id);
            if !self.leaves_its_column(id) && (is_in_front || is_beside_the_code) {
                self.view = CenterView::Home;
            }
        }
        self.remark(id, |session| session.archived = archived, cx);
    }

    pub(super) fn remark(
        &mut self,
        id: SessionId,
        edit: impl FnOnce(&mut TaskSession),
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(known) = self.known_session(id) else {
            return false;
        };
        let mut session = TaskSession::clone(&known);
        edit(&mut session);
        let marked = session.clone();
        let held = self.state.mark(id, |known| *known = marked);
        self.remark_shelved(&session);
        if held {
            cx.emit(Change::Session(id));
        }
        let session = Box::new(session);
        self.keep(StoreAsk::Marks { session }, cx);
        cx.notify();
        true
    }

    pub(super) fn keep(&mut self, ask: StoreAsk, cx: &mut Context<Self>) {
        let Some(pen) = self.pen.clone() else {
            return;
        };
        let written = cx.background_spawn(pen.writes(ask));
        cx.spawn(async move |this, cx| {
            let written = written.await;
            this.update(cx, |this, cx| match written {
                Ok(()) => this.refresh_earlier(cx),
                Err(error) => {
                    let told = Trouble::new(
                        "session-kept",
                        say::cockpit::change_to_session_was(),
                        say::cockpit::it_is_back_after(),
                    );
                    this.store_failed(&error, told, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn delete_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if self.is_running(id, cx) {
            return;
        }
        let Some(session) = self.known_session(id) else {
            return;
        };
        let Some(pen) = self.pen.clone() else {
            return self.let_go_of(&session, cx);
        };
        let ask = StoreAsk::Delete { session: id };
        let deleted = cx.background_spawn(pen.writes(ask));
        cx.spawn(async move |this, cx| {
            let deleted = deleted.await;
            this.update(cx, |this, cx| match deleted {
                Ok(()) => this.let_go_of(&session, cx),
                Err(error) => {
                    let told = Trouble::new(
                        "session-deleted",
                        say::cockpit::session_was_not_deleted(),
                        say::cockpit::it_is_still_in(),
                    );
                    this.store_failed(&error, told, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn let_go_of(&mut self, session: &Arc<TaskSession>, cx: &mut Context<Self>) {
        let id = session.id;
        self.forget_shelved(id);
        self.forget_what_was_given(id, cx);
        self.pinned.retain(|pinned| *pinned != id);
        self.dispatch(BusEvent::SessionDeleted(id), cx);
        self.refresh_earlier(cx);
        if let (Some(project), Some(_)) = (session.project_id, session.slot) {
            self.review_worktrees(project, false, cx);
        }
        cx.notify();
    }

    pub fn restore_pins(&mut self, pinned: Vec<SessionId>, cx: &mut Context<Self>) {
        self.pinned = pinned;
        self.hydrate_pins(cx);
        cx.notify();
    }

    pub(super) fn hydrate_pins(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let missing: Vec<SessionId> = self
            .pinned
            .iter()
            .copied()
            .filter(|id| self.state.session(*id).is_none())
            .collect();
        if missing.is_empty() {
            return;
        }
        let read = cx.background_spawn(async move {
            missing
                .into_iter()
                .map(|id| (id, store.session(id)))
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                for (id, found) in read {
                    match found {
                        Ok(Some(session)) if !session.archived => {
                            this.admit_pinned(Arc::new(rested(session)), cx);
                        }
                        Ok(_) => this.pinned.retain(|pinned| *pinned != id),
                        Err(error) => tracing::warn!(%error, "a pinned session was not read"),
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn lets_go_of(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.backs.forget(id);
        self.hunts.forget(id);
        self.links.forget(id);
        self.forgets_what_was_said(id);
        self.side_talks.forget(id);
        self.forge.forget(id);
        self.repairs.forget(id);
        self.sharing.forget(id);
        self.collisions.forget(id);
        self.servers.forget(id);
        self.loaded.remove(&id);
        self.pages.forget(id);
        self.turns.forget(id);
        self.forgets_the_last_turn(id);
        self.worklines.forget(id);
        self.pinned.retain(|pinned| *pinned != id);
        if !self.leaves_its_column(id) && self.selected == Some(id) {
            self.selected = None;
            self.view = CenterView::Home;
        }
        self.terminals
            .update(cx, |terminals, cx| terminals.forget(id, cx));
        self.release_device(id, cx);
    }
}
