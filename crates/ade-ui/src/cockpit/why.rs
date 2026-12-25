use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::why::{Facts, facts_of_a_turn, facts_of_an_edit, message_of, text_of};
use ade_core::{Checkpoint, Moment, SessionId, Store, TraceEvent, TraceKind, TracePayload};
use ade_git::why::{Edited, Group, Reason, Source, Told, grouped, is_the_file, told};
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
    has_no_git: bool,
    is_shared: bool,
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

fn is_an_edit_of(event: &TraceEvent, wanted: &str) -> bool {
    matches!(&event.payload, TracePayload::FileEdit { path, .. } if path.ends_with(wanted))
}

fn staged(talk: &Talk, asked: &Asked) -> Option<Why> {
    let events = talk.events();
    let edit = events
        .iter()
        .rfind(|event| is_an_edit_of(event, &asked.path))?;
    let source = Source::Edit {
        event: edit.id,
        turn: None,
    };
    Some(Why {
        source,
        facts: facts_of_an_edit(&events, edit.id, &talk.folder),
        message: None,
    })
}

fn staged_groups(talk: &Talk, files: &[FileDiff]) -> Vec<Group> {
    let events = talk.events();
    let mut groups: Vec<Group> = Vec::new();
    for file in files {
        let edit = events
            .iter()
            .rfind(|event| is_an_edit_of(event, &file.path));
        let asked = edit.and_then(|edit| events.get(message_of(&events, edit)?));
        let reason = asked.map_or(Reason::NotKnown, |asked| {
            Reason::Message(Checkpoint {
                id: asked.id.to_string(),
                note: text_of(asked).to_owned(),
                taken_at: asked.started_at,
                left_out: Vec::new(),
                late: false,
                moment: Moment::Before,
            })
        });
        match groups.iter_mut().find(|group| group.reason == reason) {
            Some(group) => group.files.push(file.clone()),
            None => groups.push(Group {
                reason,
                files: vec![file.clone()],
            }),
        }
    }
    groups
}

fn explained(talk: &Talk, asked: &Asked) -> Result<Why, GitError> {
    if let Some(why) = talk.has_no_git.then(|| staged(talk, asked)).flatten() {
        return Ok(why);
    }
    let (kept, events) = (talk.kept()?, talk.events());
    let before = asked.before.as_deref();
    let edits = edits_of(&kept, &events, [Some(&asked.path), before]);
    let known = told(&kept, &asked.path, before, &edits)?.unwrap_or_default();
    let source = match asked.is_removed {
        true => known.story.gone(asked.line),
        false => known.story.born(asked.line),
    };
    let source = source.unwrap_or(Source::NotKnown);
    let source = match talk.is_shared {
        true => source.among_others(),
        false => source,
    };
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
    if talk.has_no_git {
        return Ok(staged_groups(talk, files));
    }
    let (kept, events) = (talk.kept()?, talk.events());
    let stories: Vec<Option<Told>> = files
        .iter()
        .enumerate()
        .map(|(at, file)| {
            let before = file.old_path.as_deref();
            let edits = edits_of(&kept, &events, [Some(&file.path), before]);
            let known = (at < MOST_FILES).then(|| told(&kept, &file.path, before, &edits));
            let known = known.transpose().ok().flatten().flatten();
            known.map(|told| match talk.is_shared {
                true => told.among_others(),
                false => told,
            })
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
            has_no_git: self.reasons_need_no_git,
            is_shared: self.shares_its_folder(session),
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
        let timeline = self.state.timeline(session);
        match self.reasons_need_no_git {
            true => timeline.map_or(0, |timeline| {
                let items = timeline.items().iter();
                items.filter(|item| item.is_prompt()).count()
            }),
            false => self.points_before_messages(session),
        }
    }

    pub fn tells_reasons_without_git(&mut self) {
        self.reasons_need_no_git = true;
    }
}

fn not_told(error: GitError) {
    tracing::debug!(kind = %error.in_short(), "where a line comes from was not read");
}
