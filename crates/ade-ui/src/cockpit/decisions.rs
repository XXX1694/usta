use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{EventId, ProjectId, SessionId};
use ade_project::{Decided, Decision, MadeIn, NewDecision, decide, decisions};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};
use uuid::Uuid;

use super::{Cockpit, SpokenPlace};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub project: ProjectId,
    pub decision: Decision,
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
        let read = cx.background_spawn(async move {
            let Some((ground, (project, _))) = demo else {
                return all_in(places);
            };
            if let Err(error) = ground.lay() {
                tracing::warn!(%error, "the files of the demo could not be written");
            }
            all_in(vec![(project, ground.root)])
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
        self.known_session(session)?;
        Some(SpokenPlace {
            session,
            event: EventId::from_uuid(event),
            at,
        })
    }
}

fn all_in(places: Vec<(ProjectId, PathBuf)>) -> Vec<Arc<Kept>> {
    let mut found: Vec<Arc<Kept>> = Vec::new();
    for (project, root) in places {
        for decision in decisions(&root) {
            let name = decision.file.file_name();
            let is_known = found
                .iter()
                .any(|kept| kept.project == project && kept.decision.file.file_name() == name);
            if !is_known {
                found.push(Arc::new(Kept { project, decision }));
            }
        }
    }
    found.sort_by(|left, right| right.decision.date.cmp(&left.decision.date));
    found
}
