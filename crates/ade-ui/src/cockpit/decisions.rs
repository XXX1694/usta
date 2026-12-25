use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{EventId, ProjectId, SessionId, Store};
use ade_project::{Decided, Decision, MadeIn, NewDecision, decide, decisions, mark_the_replaced};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};
use uuid::Uuid;

use super::{Cockpit, SpokenPlace};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub project: ProjectId,
    pub decision: Decision,
    pub is_talk_kept: bool,
}

#[derive(Default)]
pub(super) struct Decisions {
    known: Vec<Arc<Kept>>,
    looking: Option<Task<()>>,
    asked_for: Option<PathBuf>,
}

impl Cockpit {
    pub fn decisions(&self) -> &[Arc<Kept>] {
        &self.decided.known
    }

    pub fn decisions_of(&self, project: ProjectId) -> impl Iterator<Item = &Arc<Kept>> {
        let known = self.decided.known.iter();
        known.filter(move |kept| kept.project == project)
    }

    pub fn decided_at(&self, event: EventId) -> Option<&Arc<Kept>> {
        let event = event.to_string();
        self.decided.known.iter().find(|kept| {
            let made_in = kept.decision.made_in.as_ref();
            made_in.is_some_and(|made_in| made_in.event == event)
        })
    }

    pub fn show_decision(&mut self, project: ProjectId, file: PathBuf, cx: &mut Context<Self>) {
        self.decided.asked_for = Some(file);
        self.open_project(project, cx);
    }

    pub fn asks_for_a_decision(&self) -> bool {
        self.decided.asked_for.is_some()
    }

    pub fn take_the_decision(&mut self) -> Option<PathBuf> {
        self.decided.asked_for.take()
    }

    pub fn go_where_it_was_decided(
        &mut self,
        made_in: &MadeIn,
        words: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(place) = self.place_of(made_in) {
            self.reach_place(place, words, cx);
        }
    }

    pub fn look_at_decisions(&mut self, cx: &mut Context<Self>) {
        let mut places: Vec<(ProjectId, PathBuf)> = Vec::new();
        for project in self.state.projects() {
            places.push((project.id, project.root.clone()));
            for session in self.state.sessions_in(project.id) {
                let place = (project.id, session.project_root.clone());
                if !places.contains(&place) {
                    places.push(place);
                }
            }
        }
        let demo = self.demo_ground.clone().zip(places.first().cloned());
        let store = self.store.clone();
        let read = cx.background_spawn(async move {
            let store = store.as_deref();
            let Some((ground, (project, _))) = demo else {
                return all_in(places, store);
            };
            ground.stand();
            all_in(vec![(project, ground.root)], store)
        });
        self.decided.looking = Some(cx.spawn(async move |this, cx| {
            let known = read.await;
            this.update(cx, |this, cx| {
                if this.decided.known != known {
                    this.decided.known = known;
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    pub fn decide(
        &self,
        root: PathBuf,
        new: NewDecision,
        cx: &mut Context<Self>,
    ) -> Task<Result<Decided, String>> {
        let kept =
            cx.background_spawn(
                async move { decide(&root, &new).map_err(|error| error.to_string()) },
            );
        cx.spawn(async move |this, cx| {
            let kept = kept.await;
            this.update(cx, |this, cx| this.look_at_decisions(cx)).ok();
            kept
        })
    }

    pub fn place_of(&self, made_in: &MadeIn) -> Option<SpokenPlace> {
        let id = |text: &str| Uuid::parse_str(text).ok();
        let session = SessionId::from_uuid(id(&made_in.session)?);
        let event = id(&made_in.event)?;
        let (seconds, part) = event.get_timestamp()?.to_unix();
        let at = DateTime::<Utc>::from_timestamp(i64::try_from(seconds).ok()?, part)?;
        let is_kept = |kept: &&Arc<Kept>| kept.decision.made_in.as_ref() == Some(made_in);
        let mut kept = self.decided.known.iter().filter(is_kept);
        if self.known_session(session).is_none() && !kept.any(|kept| kept.is_talk_kept) {
            return None;
        }
        Some(SpokenPlace {
            session,
            event: EventId::from_uuid(event),
            at,
        })
    }
}

fn all_in(places: Vec<(ProjectId, PathBuf)>, store: Option<&Store>) -> Vec<Arc<Kept>> {
    let mut of_projects: Vec<(ProjectId, Vec<Decision>)> = Vec::new();
    for (project, root) in places {
        let at = of_projects.iter().position(|(known, _)| *known == project);
        let at = at.unwrap_or_else(|| {
            of_projects.push((project, Vec::new()));
            of_projects.len() - 1
        });
        let known = &mut of_projects[at].1;
        for decision in decisions(&root) {
            let name = decision.file.file_name();
            if !known.iter().any(|other| other.file.file_name() == name) {
                known.push(decision);
            }
        }
    }
    let mut found = Vec::new();
    for (project, mut known) in of_projects {
        mark_the_replaced(&mut known);
        found.extend(known.into_iter().map(|decision| {
            Arc::new(Kept {
                project,
                is_talk_kept: is_talk_kept(&decision, store),
                decision,
            })
        }));
    }
    found.sort_by(|left, right| right.decision.date.cmp(&left.decision.date));
    found
}

fn is_talk_kept(decision: &Decision, store: Option<&Store>) -> bool {
    let session = decision
        .made_in
        .as_ref()
        .and_then(|made_in| Uuid::parse_str(&made_in.session).ok())
        .map(SessionId::from_uuid);
    let kept = store.zip(session).map(|(store, id)| store.session(id));
    matches!(kept, Some(Ok(Some(_))))
}
