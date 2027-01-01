use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ade_core::{
    BusEvent, BusRecv, EarlierTitle, ProjectId, SessionId, Store, StoreError, TaskSession, Worn,
};
use ade_words as say;
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::{Cockpit, Trouble};
use crate::storage::rested;

const PAGE: usize = 8;
const SEARCHABLE: usize = 2_000;

type Shelf = (ProjectId, bool);

#[derive(Debug)]
struct Unfolded {
    limit: usize,
    rows: Vec<Arc<TaskSession>>,
}

#[derive(Debug, Default)]
pub(super) struct Earlier {
    counts: HashMap<Shelf, usize>,
    unfolded: HashMap<Shelf, Unfolded>,
    held: HashSet<SessionId>,
    asked: u64,
    pub(super) wanted: Option<SessionId>,
}

struct Read {
    counts: HashMap<Shelf, usize>,
    rows: Vec<(Shelf, Vec<TaskSession>)>,
    heirs: Vec<TaskSession>,
}

fn read(
    store: &Store,
    held: &[SessionId],
    wanted: Vec<(Shelf, usize)>,
    bare: Vec<ProjectId>,
) -> Result<Read, StoreError> {
    let counts: HashMap<Shelf, usize> = store
        .earlier_counts(held)?
        .into_iter()
        .map(|found| ((found.project, found.archived), found.count))
        .collect();
    let mut rows = Vec::new();
    for (shelf, limit) in wanted {
        let found = store.earlier_sessions(shelf.0, shelf.1, held, limit)?;
        let found = found.into_iter().map(Worn::as_it_was_kept).collect();
        rows.push((shelf, found));
    }
    let mut heirs = Vec::new();
    for project in bare {
        if counts.contains_key(&(project, false)) {
            heirs.extend(store.earlier_sessions(project, false, held, 1)?);
        }
    }
    Ok(Read {
        counts,
        rows,
        heirs,
    })
}

impl Cockpit {
    fn ended_in_window(&self, shelf: Shelf) -> impl Iterator<Item = &Arc<TaskSession>> {
        self.state.sessions().iter().filter(move |session| {
            !self.state.is_listed(session)
                && !self.is_held_in_the_list(session.id)
                && session.project_id == Some(shelf.0)
                && session.archived == shelf.1
                && !self.is_pinned(session.id)
        })
    }

    pub fn earlier_count(&self, project: ProjectId, archived: bool) -> usize {
        let shelf = (project, archived);
        let stored = self.earlier.counts.get(&shelf).copied().unwrap_or(0);
        stored + self.ended_in_window(shelf).count()
    }

    pub fn earlier_unfolded(&self, project: ProjectId, archived: bool) -> bool {
        self.earlier.unfolded.contains_key(&(project, archived))
    }

    pub fn earlier_sessions(&self, project: ProjectId, archived: bool) -> Vec<Arc<TaskSession>> {
        let shelf = (project, archived);
        let Some(unfolded) = self.earlier.unfolded.get(&shelf) else {
            return Vec::new();
        };
        let mut sessions: Vec<Arc<TaskSession>> = self.ended_in_window(shelf).cloned().collect();
        sessions.extend(
            unfolded
                .rows
                .iter()
                .filter(|row| self.state.session(row.id).is_none())
                .cloned(),
        );
        sessions.sort_by_key(|session| std::cmp::Reverse((session.updated_at, session.id)));
        sessions.truncate(unfolded.limit);
        sessions
    }

    pub fn toggle_earlier(&mut self, project: ProjectId, archived: bool, cx: &mut Context<Self>) {
        let shelf = (project, archived);
        if self.earlier.unfolded.remove(&shelf).is_some() {
            if !archived {
                self.earlier.unfolded.remove(&(project, true));
            }
        } else {
            let unfolded = Unfolded {
                limit: PAGE,
                rows: Vec::new(),
            };
            self.earlier.unfolded.insert(shelf, unfolded);
            self.refresh_earlier(cx);
        }
        cx.notify();
    }

    pub fn show_more_earlier(
        &mut self,
        project: ProjectId,
        archived: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(unfolded) = self.earlier.unfolded.get_mut(&(project, archived)) {
            unfolded.limit += PAGE;
            self.refresh_earlier(cx);
            cx.notify();
        }
    }

    pub fn known_session(&self, id: SessionId) -> Option<Arc<TaskSession>> {
        let shelved = || {
            self.earlier
                .unfolded
                .values()
                .flat_map(|unfolded| &unfolded.rows)
                .find(|row| row.id == id)
        };
        self.state.session(id).or_else(shelved).cloned()
    }

    pub(super) fn hold(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.earlier.wanted = Some(id);
        if self.state.session(id).is_some() {
            return;
        }
        if let Some(session) = self.known_session(id) {
            self.admit(session, cx);
        }
    }

    fn admit(&mut self, session: Arc<TaskSession>, cx: &mut Context<Self>) {
        self.receive(vec![BusRecv::Event(BusEvent::Session(session))], cx);
    }

    pub(super) fn admit_pinned(&mut self, session: Arc<TaskSession>, cx: &mut Context<Self>) {
        if self.state.session(session.id).is_none() {
            self.admit(session, cx);
        }
    }

    pub(super) fn forget_shelved(&mut self, id: SessionId) {
        for unfolded in self.earlier.unfolded.values_mut() {
            unfolded.rows.retain(|row| row.id != id);
        }
    }

    pub(super) fn remark_shelved(&mut self, session: &TaskSession) {
        for ((_, archived), unfolded) in &mut self.earlier.unfolded {
            unfolded
                .rows
                .retain(|row| row.id != session.id || session.archived == *archived);
            for row in unfolded.rows.iter_mut().filter(|row| row.id == session.id) {
                *row = Arc::new(session.clone());
            }
        }
    }

    pub fn open_earlier(&mut self, session: Arc<TaskSession>, cx: &mut Context<Self>) {
        let id = session.id;
        if self.state.session(id).is_none() {
            if self.turns_to(id) {
                self.terminal_maximized = false;
            }
            self.admit(session, cx);
        }
        self.open_session(id, cx);
    }

    pub fn resume_earlier(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        self.hold(id, cx);
        self.resume_session(id, window, cx);
    }

    pub fn reach_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if let Some(session) = self.known_session(id) {
            return self.open_earlier(session, cx);
        }
        let Some(store) = self.store.clone() else {
            return;
        };
        let read = cx.background_spawn(async move { store.session(id) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| match read {
                Ok(Some(session)) => this.open_earlier(Arc::new(rested(session)), cx),
                Ok(None) => {}
                Err(error) => this.say_unread(&error, cx),
            })
            .ok();
        })
        .detach();
    }

    fn held_ids(&self) -> Vec<SessionId> {
        self.state
            .sessions()
            .iter()
            .map(|session| session.id)
            .collect()
    }

    pub fn earlier_titles(&self, cx: &mut Context<Self>) -> Task<Vec<EarlierTitle>> {
        let mut titles: Vec<EarlierTitle> = self
            .state
            .sessions()
            .iter()
            .filter(|session| !self.state.is_open(session) && !session.archived)
            .filter(|session| !self.is_pinned(session.id))
            .map(|session| EarlierTitle {
                id: session.id,
                project: session.project_id,
                agent: session.agent,
                title: session.title.clone(),
                updated_at: session.updated_at,
            })
            .collect();
        let store = self.store.clone();
        let held = self.held_ids();
        cx.background_spawn(async move {
            match store.map(|store| store.earlier_titles(&held, SEARCHABLE)) {
                Some(Ok(stored)) => titles.extend(stored),
                Some(Err(error)) => tracing::warn!(%error, "earlier titles could not be read"),
                None => {}
            }
            titles
        })
    }

    pub(super) fn follow_earlier(&mut self, cx: &mut Context<Self>) {
        let sessions = self.state.sessions();
        let same = sessions.len() == self.earlier.held.len()
            && sessions
                .iter()
                .all(|session| self.earlier.held.contains(&session.id));
        if !same {
            self.refresh_earlier(cx);
        }
    }

    pub(super) fn refresh_earlier(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let held = self.held_ids();
        self.earlier.held = held.iter().copied().collect();
        self.earlier.asked += 1;
        let asked = self.earlier.asked;
        let wanted: Vec<(Shelf, usize)> = self
            .earlier
            .unfolded
            .iter()
            .map(|(shelf, unfolded)| (*shelf, unfolded.limit))
            .collect();
        let bare: Vec<ProjectId> = self
            .state
            .quiet_projects()
            .into_iter()
            .filter(|(_, last)| last.is_none())
            .map(|(project, _)| project.id)
            .collect();
        let job = cx.background_spawn(async move { read(&store, &held, wanted, bare) });
        cx.spawn(async move |this, cx| {
            let read = job.await;
            this.update(cx, |this, cx| {
                if this.earlier.asked != asked {
                    return;
                }
                match read {
                    Ok(read) => this.shelve(read, cx),
                    Err(error) => this.say_unread(&error, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn shelve(&mut self, read: Read, cx: &mut Context<Self>) {
        self.earlier.counts = read.counts;
        for (shelf, rows) in read.rows {
            if let Some(unfolded) = self.earlier.unfolded.get_mut(&shelf) {
                unfolded.rows = rows
                    .into_iter()
                    .map(|session| Arc::new(rested(session)))
                    .collect();
            }
        }
        for heir in read.heirs {
            self.admit(Arc::new(rested(heir)), cx);
        }
        cx.notify();
    }

    pub(super) fn say_unread(&mut self, error: &StoreError, cx: &mut Context<Self>) {
        self.store_failed(
            error,
            Trouble::new(
                "earlier",
                say::cockpit::earlier_sessions_could_not(),
                say::cockpit::they_are_still_there(),
            ),
            cx,
        );
    }
}
