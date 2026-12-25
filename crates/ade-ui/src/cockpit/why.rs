use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::why::{Facts, facts_of_a_turn, facts_of_an_edit};
use ade_core::{Checkpoint, SessionId, Store, TraceEvent, TraceKind, TracePayload};
use ade_git::why::{Edited, Group, Source, Told, grouped, is_the_file, told};
use ade_git::{Checkpoints, FileDiff, GitError};
use chrono::TimeDelta;
use gpui_kit::{App, AppContext as _, Task};

use super::Cockpit;

const BELONGS_WITHIN: TimeDelta = TimeDelta::seconds(15);
const MOST_FILES: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct Why {
    pub source: Source,
    pub facts: Facts,
    pub message: Option<Checkpoint>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub path: String,
    pub before: Option<String>,
    pub line: u32,
    pub is_removed: bool,
}

struct Talk {
    session: SessionId,
    folder: PathBuf,
    told: Vec<Arc<TraceEvent>>,
    store: Option<Arc<Store>>,
}

impl Talk {
    fn events(&self) -> Vec<Arc<TraceEvent>> {
        let kept = self.store.as_ref();
        let kept = kept.and_then(|store| store.trace_events(self.session).ok());
        let mut events: Vec<Arc<TraceEvent>> = kept.into_iter().flatten().map(Arc::new).collect();
        let known: HashSet<_> = events.iter().map(|event| event.id).collect();
        let fresh = self.told.iter().filter(|event| !known.contains(&event.id));
        events.extend(fresh.cloned());
        events.sort_by_key(|event| event.started_at);
        events
    }

    fn kept(&self) -> Result<Checkpoints, GitError> {
        Checkpoints::of(&self.folder, &self.session.to_string())
    }
}

fn edits_of(
    kept: &Checkpoints,
    events: &[Arc<TraceEvent>],
    paths: [Option<&str>; 2],
) -> Vec<Edited> {
    let edits = events.iter().filter_map(|event| {
        let TracePayload::FileEdit { path, diff, .. } = &event.payload else {
            return None;
        };
        let mut paths = paths.into_iter().flatten();
        paths
            .any(|known| is_the_file(kept.root(), known, path))
            .then(|| Edited {
                event: event.id,
                at: event.finished_at.unwrap_or(event.started_at),
                diff: diff.clone(),
            })
    });
    edits.collect()
}

fn asked_at(events: &[Arc<TraceEvent>], message: &Checkpoint) -> Option<Arc<TraceEvent>> {
    let apart = |event: &Arc<TraceEvent>| (event.started_at - message.taken_at).abs();
    let prompts = events
        .iter()
        .filter(|event| event.kind == TraceKind::Prompt && event.agent_id.is_none());
    let nearest = prompts.min_by_key(|event| apart(event))?;
    (apart(nearest) <= BELONGS_WITHIN).then(|| Arc::clone(nearest))
}

fn explained(talk: &Talk, asked: &Asked) -> Result<Why, GitError> {
    let (kept, events) = (talk.kept()?, talk.events());
    let before = asked.before.as_deref();
    let edits = edits_of(&kept, &events, [Some(&asked.path), before]);
    let known = told(&kept, &asked.path, before, &edits)?.unwrap_or_default();
    let source = match asked.is_removed {
        true => known.story.gone(asked.line),
        false => known.story.born(asked.line),
    };
    let source = source.unwrap_or(Source::NotKnown);
    let message = source
        .turn()
        .and_then(|turn| known.messages.get(turn))
        .cloned();
    let facts = match source {
        Source::Edit { event, .. } => facts_of_an_edit(&events, event, &talk.folder),
        Source::Meanwhile { .. } => {
            let asked = message
                .as_ref()
                .and_then(|message| asked_at(&events, message));
            asked.map_or_else(Facts::default, |asked| {
                facts_of_a_turn(&events, asked.id, &talk.folder)
            })
        }
        Source::Before | Source::Person { .. } | Source::NotKnown => Facts::default(),
    };
    Ok(Why {
        source,
        facts,
        message,
    })
}

fn by_messages(talk: &Talk, files: &[FileDiff]) -> Result<Vec<Group>, GitError> {
    let (kept, events) = (talk.kept()?, talk.events());
    let stories: Vec<Option<Told>> = files
        .iter()
        .enumerate()
        .map(|(at, file)| {
            let before = file.old_path.as_deref();
            let edits = edits_of(&kept, &events, [Some(&file.path), before]);
            let known = (at < MOST_FILES).then(|| told(&kept, &file.path, before, &edits));
            known.transpose().ok().flatten().flatten()
        })
        .collect();
    Ok(grouped(files, &stories))
}

impl Cockpit {
    fn talk_of(&self, session: SessionId) -> Option<Talk> {
        let known = self.state.session(session)?;
        let timeline = self.state.timeline(session);
        Some(Talk {
            session,
            folder: known.project_root.clone(),
            told: timeline
                .into_iter()
                .flat_map(|timeline| timeline.told_events().cloned())
                .collect(),
            store: self.store.clone(),
        })
    }

    pub fn explains(&self, session: SessionId, asked: Asked, cx: &App) -> Task<Option<Why>> {
        let talk = self.talk_of(session);
        cx.background_spawn(async move {
            let known = explained(&talk?, &asked);
            known.map_err(not_told).ok()
        })
    }

    pub fn changes_by_messages(
        &self,
        session: SessionId,
        files: Vec<FileDiff>,
        cx: &App,
    ) -> Task<Option<Vec<Group>>> {
        let talk = self.talk_of(session);
        cx.background_spawn(async move { by_messages(&talk?, &files).map_err(not_told).ok() })
    }

    pub fn messages_kept(&self, session: SessionId) -> usize {
        self.messages_to_go_back_to(session).len()
    }
}

fn not_told(error: GitError) {
    tracing::debug!(kind = %error.in_short(), "where a line comes from was not read");
}
