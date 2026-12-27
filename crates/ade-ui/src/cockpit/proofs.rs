use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, Evidence, Proof, QueuedTask, SessionId, TaskSession, Tone, time,
};
use ade_words::{Tongue, tongue};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, GitView};
use crate::evidence::{Checked, Judged};
use crate::signal::{self, Sign};

struct Known {
    proof: Arc<Proof>,
    judged: RefCell<Option<(Tongue, Option<Rc<Judged>>)>>,
}

#[derive(Default)]
pub(super) struct Proofs {
    known: HashMap<SessionId, Known>,
    saved: HashMap<SessionId, DateTime<Utc>>,
}

impl Proofs {
    fn takes(&mut self, mut proof: Arc<Proof>) {
        let session = proof.session_id;
        let saved = self.saved.get(&session).copied();
        if let Some(at) = saved.filter(|at| Some(*at) > proof.changed_at) {
            Arc::make_mut(&mut proof).may_have_changed(at);
        }
        self.known.insert(session, Known::new(proof));
    }
}

impl Known {
    fn new(proof: Arc<Proof>) -> Self {
        Self {
            proof,
            judged: RefCell::default(),
        }
    }

    fn judged(&self) -> Option<Rc<Judged>> {
        let spoken = tongue();
        let mut kept = self.judged.borrow_mut();
        match &*kept {
            Some((said, judged)) if *said == spoken => judged.clone(),
            _ => {
                let judged = Judged::of(&self.proof).map(Rc::new);
                *kept = Some((spoken, judged.clone()));
                judged
            }
        }
    }
}

fn is_busy(session: &TaskSession) -> bool {
    matches!(
        session.agent_status,
        AgentStatus::Working | AgentStatus::NeedsYou
    )
}

impl Cockpit {
    fn known_proof(&self, session: &TaskSession) -> Option<&Known> {
        let known = self.proofs.known.get(&session.id)?;
        if is_busy(session) {
            return None;
        }
        let timeline = self.state.timeline(session.id);
        let worked = timeline.and_then(|told| self.turns().last_worked(session.id, told));
        let is_the_last_work = worked.is_none_or(|worked| worked <= known.proof.began_at);
        is_the_last_work.then_some(known)
    }

    pub fn proof_of(&self, session: &TaskSession) -> Option<&Arc<Proof>> {
        self.known_proof(session).map(|known| &known.proof)
    }

    pub(crate) fn judged(&self, session: &TaskSession) -> Option<Rc<Judged>> {
        self.known_proof(session)?.judged()
    }

    pub(crate) fn pass_holds(&self, session: &TaskSession) -> bool {
        let Some(Known { proof, .. }) = self.proofs.known.get(&session.id) else {
            return true;
        };
        let timeline = self.state.timeline(session.id);
        let saved = self.proofs.saved.get(&session.id).copied();
        let since = saved.map_or(proof.ended_at, |saved| saved.max(proof.ended_at));
        proof.checks_of_the_project_hold()
            || timeline.is_some_and(|told| signal::has_passed_since(told, since))
    }

    pub(crate) fn a_person_saved(&mut self, files: &[PathBuf], cx: &mut Context<Self>) {
        let is_beside = |session: &&Arc<TaskSession>| {
            let root = &session.project_root;
            files.iter().any(|file| file.starts_with(root)) && !self.has_handed_all_in(session)
        };
        let beside = self.state.sessions().iter().filter(is_beside);
        let beside: Vec<SessionId> = beside.map(|session| session.id).collect();
        for session in beside {
            self.proofs.saved.insert(session, time::now());
            if let Some(known) = self.proofs.known.remove(&session) {
                self.proofs.takes(known.proof);
            }
        }
        cx.notify();
    }

    pub(crate) fn a_person_reverted(&mut self, root: &Path, cx: &mut Context<Self>) {
        let beside = self
            .state
            .sessions()
            .iter()
            .filter(|session| session.project_root == root);
        let beside: Vec<SessionId> = beside.map(|session| session.id).collect();
        for session in beside {
            self.proofs.saved.insert(session, time::now());
            if let Some(known) = self.proofs.known.remove(&session) {
                self.proofs.takes(known.proof);
            }
        }
        cx.notify();
    }

    pub(crate) fn changed_since_night(&self, task: &QueuedTask) -> bool {
        let Some(session) = task.session_id.and_then(|id| self.state.session(id)) else {
            return false;
        };
        let morning = self.state.queue().morning(task.id);
        let proof = self.proof_of(session);
        let proof_changed = proof.is_some_and(|proof| proof.changed_at > Some(proof.ended_at));
        let saved_after = self
            .proofs
            .saved
            .get(&session.id)
            .copied()
            .is_some_and(|at| {
                morning.is_some_and(|morning| at > morning.made_at)
                    || proof.is_some_and(|proof| at > proof.ended_at)
            });
        proof_changed || saved_after
    }

    pub fn evidence_of(&self, session: &TaskSession) -> Option<Evidence> {
        let evidence = self.judged(session)?.evidence.clone();
        let is_of_its_commit = evidence.tone == Tone::Proven && self.has_handed_all_in(session);
        Some(match is_of_its_commit {
            true => evidence.without_what_came_after(),
            false => evidence,
        })
    }

    pub(crate) fn evidence_over_the_files(&self, session: &TaskSession) -> Option<Evidence> {
        let is_committed = self.proof_of(session)?.is_committed;
        let is_of_these_files = !is_committed && !self.has_handed_all_in(session);
        let is_all_there = self.unsaved_in(session.id).is_empty();
        (is_of_these_files && is_all_there).then(|| self.evidence_of(session))?
    }

    pub(super) fn sees_what_fell(&mut self) {
        let now = time::now();
        let has_fallen = |session: &&Arc<TaskSession>| {
            let judged = self.judged(session);
            judged.is_some_and(|judged| judged.has_fallen())
                && signal::known(session, self, now).sign == Sign::Failed
        };
        let sessions = self.state.sessions().iter();
        let fell: HashSet<SessionId> = sessions.filter(has_fallen).map(|it| it.id).collect();
        self.state.fell = fell;
    }

    pub(super) fn hear_proofs(&mut self, batch: &[BusRecv]) {
        for message in batch {
            match message {
                BusRecv::Event(BusEvent::Proof(proof)) => {
                    self.proofs.takes(Arc::clone(proof));
                }
                BusRecv::Event(BusEvent::SessionDeleted(id)) => {
                    self.proofs.known.remove(id);
                    self.proofs.saved.remove(id);
                }
                _ => {}
            }
        }
    }

    pub(super) fn read_the_proof(&self, id: SessionId, cx: &mut Context<Self>) {
        let session = self.state.session(id).cloned();
        self.reads(session.into_iter().collect(), cx);
    }

    pub(super) fn read_the_proofs(&self, root: &Path, cx: &mut Context<Self>) {
        let may_age = |session: &TaskSession| {
            let judged = self.judged(session);
            let checked = Checked::of(session, judged.as_deref(), false);
            judged.is_none() || checked == Some(Checked::Passed)
        };
        let is_told = |session: &TaskSession| {
            let rests = self.state.is_open(session) && !is_busy(session);
            let is_kept = self.has_handed_all_in(session) && self.judged(session).is_some();
            !is_kept && (self.selected == Some(session.id) || rests && may_age(session))
        };
        let here = self.state.sessions().iter();
        let here = here.filter(|session| session.project_root == root);
        let told = here.filter(|session| is_told(session)).cloned().collect();
        self.reads(told, cx);
    }

    fn reads(&self, sessions: Vec<Arc<TaskSession>>, cx: &mut Context<Self>) {
        let Some(home) = self.home().filter(|_| !sessions.is_empty()) else {
            return;
        };
        let told = sessions.into_iter().map(|session| {
            let view = self.git_of(&session).map(Arc::clone);
            (session, view)
        });
        let told: Vec<(Arc<TaskSession>, Option<Arc<GitView>>)> = told.collect();
        let read = cx.background_spawn(async move {
            let read = told.iter().filter_map(|(session, view)| {
                let files = view.iter().flat_map(|view| &view.files);
                let files: Vec<String> = files.map(|file| file.path.clone()).collect();
                let folder = &session.project_root;
                match session.slot {
                    Some(_) => ade_bridge::latest_proof(&home, session.id, folder, &files),
                    None => ade_bridge::proof_of_its_work(&home, session.id, folder, &files),
                }
            });
            read.map(Arc::new).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| this.takes_proofs(read, cx)).ok();
        })
        .detach();
    }

    fn takes_proofs(&mut self, read: Vec<Arc<Proof>>, cx: &mut Context<Self>) {
        for proof in read {
            let known = self.proofs.known.get(&proof.session_id);
            let age = |proof: &Proof| (proof.began_at, proof.changed_at);
            let is_older = known.is_some_and(|known| age(&proof) < age(&known.proof));
            if is_older || known.is_some_and(|known| known.proof == proof) {
                continue;
            }
            self.proofs.takes(proof);
            cx.notify();
        }
    }
}
