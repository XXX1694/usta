mod read;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, BusRecv, LineOfWork, SessionId, TraceKind, time};
use gpui_kit::{AppContext as _, Context};

use self::read::{Place, learns_the_commits, read};
use super::{Change, Cockpit};
use crate::closed::Part;
use crate::tokens::waits;

const READS_AGAIN: [Duration; 3] = [
    waits::HISTORY_AGAIN,
    Duration::from_secs(15),
    Duration::from_secs(60),
];

#[derive(Default)]
pub(super) struct Worklines {
    known: HashMap<SessionId, LineOfWork>,
    read: HashSet<SessionId>,
    tries: HashMap<SessionId, usize>,
}

impl Worklines {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.known.remove(&session);
        self.read.remove(&session);
        self.tries.remove(&session);
    }

    pub(super) fn is_read_anew(&mut self) {
        self.read.clear();
        self.tries.clear();
    }
}

impl Cockpit {
    pub fn line_of(&self, session: SessionId) -> Option<&LineOfWork> {
        let known = self.worklines.known.get(&session)?;
        (!known.requests().is_empty()).then_some(known)
    }

    fn place_of_a_line(&self, session: SessionId) -> Option<Place> {
        let known = self.state.session(session)?;
        Some(Place {
            session,
            folder: known.project_root.clone(),
            home: self.home(),
        })
    }

    pub(super) fn hear_the_lines(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        if !Part::Line.is_open() {
            return;
        }
        for message in batch {
            let BusRecv::Event(event) = message else {
                continue;
            };
            match event {
                BusEvent::Trace(event) => {
                    let line = self.worklines.known.entry(event.session_id).or_default();
                    let is_asked = event.kind == TraceKind::Prompt;
                    if line.hears(event) && is_asked && self.selected == Some(event.session_id) {
                        self.shows_the_edits_of_now(cx);
                    }
                }
                BusEvent::Proof(proof) => {
                    if let Some(line) = self.worklines.known.get_mut(&proof.session_id) {
                        line.proves(proof);
                    }
                }
                _ => {}
            }
        }
        self.reads_the_lines(cx);
    }

    pub(super) fn reads_the_lines(&mut self, cx: &mut Context<Self>) {
        let at_work = self.state.active_sessions();
        let at_work = at_work.filter(|session| session.agent_status == AgentStatus::Working);
        let of_the_night = self.state.queue().tasks().iter();
        let of_the_night =
            of_the_night.filter(|task| task.step.is_over() && task.seen_at.is_none());
        let wanted = self.in_use().chain(at_work.map(|session| session.id));
        let wanted = wanted.chain(of_the_night.filter_map(|task| task.session_id));
        let wanted: Vec<SessionId> = wanted.collect();
        self.reads_these_lines(&wanted, cx);
    }

    pub(super) fn reads_these_lines(&mut self, wanted: &[SessionId], cx: &mut Context<Self>) {
        let Some(store) = self.store.clone().filter(|_| Part::Line.is_open()) else {
            return;
        };
        let wanted = wanted.iter().copied();
        let unread = wanted.filter(|id| !self.worklines.read.contains(id));
        let unread: Vec<Place> = unread.filter_map(|id| self.place_of_a_line(id)).collect();
        for place in unread {
            if !self.worklines.read.insert(place.session) {
                continue;
            }
            let (store, session) = (Arc::clone(&store), place.session);
            let read = cx.background_spawn(async move { read(&store, &place) });
            cx.spawn(async move |this, cx| {
                let read = read.await;
                this.update(cx, |this, cx| match read {
                    Ok(line) => {
                        this.worklines.tries.remove(&session);
                        this.joins_a_line(session, line, cx);
                    }
                    Err(error) => {
                        tracing::warn!(%error, "the earlier part of a line was not read");
                        this.reads_a_line_later(session, cx);
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    fn reads_a_line_later(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let tried = self.worklines.tries.entry(session).or_default();
        let Some(&wait) = READS_AGAIN.get(*tried) else {
            return;
        };
        *tried += 1;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                this.worklines.read.remove(&session);
                this.reads_the_lines(cx);
            })
            .ok();
        })
        .detach();
    }

    fn joins_a_line(&mut self, session: SessionId, earlier: LineOfWork, cx: &mut Context<Self>) {
        let known = self.worklines.known.entry(session).or_default();
        known.joins(session, earlier);
        cx.notify();
    }

    pub(super) fn a_line_hears(&mut self, change: &Change, cx: &mut Context<Self>) {
        let Change::Committed(session) = *change else {
            return;
        };
        if !Part::Line.is_open() {
            return;
        }
        let pretended = self.pretended_commits().last();
        let pretended = pretended.map(|(_, subject)| subject.to_owned());
        if let Some(subject) = pretended {
            let known = self.worklines.known.entry(session).or_default();
            known.keeps_a_commit(session, &subject.clone(), (time::now(), subject));
            return cx.notify();
        }
        let (_, made) = self.commits_told();
        let hash = made.into_iter().rev().find(|(_, own)| *own == session);
        let Some(((hash, _), place)) = hash.zip(self.place_of_a_line(session)) else {
            return;
        };
        let read = cx.background_spawn(async move {
            let mut line = LineOfWork::default();
            learns_the_commits(&mut line, &place, &[hash]);
            line
        });
        cx.spawn(async move |this, cx| {
            let line = read.await;
            this.update(cx, |this, cx| this.joins_a_line(session, line, cx))
                .ok();
        })
        .detach();
    }

    pub(super) fn the_lines_learn_the_proofs(&mut self) {
        let known: Vec<SessionId> = self.worklines.known.keys().copied().collect();
        for id in known {
            let proof = self.state.session(id).and_then(|it| self.proof_of(it));
            let proof = proof.cloned();
            let line = self.worklines.known.get_mut(&id);
            if let Some((line, proof)) = line.zip(proof) {
                line.proves(&proof);
            }
        }
    }
}
