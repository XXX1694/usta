use std::fs;
use std::path::Path;

use ade_core::broke::whose;
use ade_core::{Checkpoint, EventId, Moment};
use chrono::{DateTime, Utc};

use super::{Patch, Step, Story};
use crate::checkpoint::{Checkpoints, TextThen};
use crate::diff::{Side, classify};
use crate::error::GitError;
use crate::run::Git;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edited {
    pub event: EventId,
    pub at: DateTime<Utc>,
    pub diff: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub story: Story,
    pub messages: Vec<Checkpoint>,
}

impl Told {
    #[must_use]
    pub fn among_others(self) -> Self {
        Self {
            story: self.story.among_others(),
            ..self
        }
    }
}

pub fn is_the_file(root: &Path, path: &str, told: &str) -> bool {
    let told = Path::new(told);
    if told.is_relative() {
        return told == Path::new(path);
    }
    let is_under = |root: &Path| {
        told.strip_prefix(root)
            .is_ok_and(|inside| inside == Path::new(path))
    };
    is_under(root) || root.canonicalize().is_ok_and(|root| is_under(&root))
}

pub fn told(
    kept: &Checkpoints,
    path: &str,
    before: Option<&str>,
    edits: &[Edited],
) -> Result<Option<Told>, GitError> {
    let committed = committed(kept.root(), before.unwrap_or(path));
    let Some(now) = now(&kept.root().join(path)) else {
        return Ok(None);
    };
    let texts = kept.texts_of(path, before)?;
    if texts.iter().any(|then| !then.is_known) {
        return Ok(None);
    }
    let saved = kept.saved_by_hand(path)?;
    Ok(Some(joined(committed, texts, now, (edits, &saved))))
}

fn committed(root: &Path, path: &str) -> Option<String> {
    let name = format!("HEAD:./{path}");
    let bytes = Git::at(root).run(&["cat-file", "blob", &name]).ok()?;
    match classify(bytes) {
        Side::Text(text) => Some(text),
        _ => None,
    }
}

fn now(file: &Path) -> Option<Option<String>> {
    match fs::read(file) {
        Ok(bytes) => match classify(bytes) {
            Side::Text(text) => Some(Some(text)),
            _ => None,
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(None),
        Err(_) => None,
    }
}

pub(super) fn joined(
    committed: Option<String>,
    texts: Vec<TextThen>,
    now: Option<String>,
    (edits, saved): (&[Edited], &[DateTime<Utc>]),
) -> Told {
    let mut messages: Vec<Checkpoint> = Vec::new();
    let mut steps = Vec::new();
    let patches = |from: Option<DateTime<Utc>>, to: Option<DateTime<Utc>>| {
        let in_time = move |edit: &&Edited| {
            from.is_none_or(|from| edit.at > from) && to.is_none_or(|to| edit.at <= to)
        };
        let found = edits.iter().filter(in_time);
        found
            .map(|edit| Patch::read(edit.event, &edit.diff))
            .collect()
    };
    let Some(first) = texts.first() else {
        let step = Step {
            turn: None,
            hand: ade_core::broke::Hand::NotKnown,
            by_hand: false,
            edits: patches(None, None),
            text: now,
        };
        let story = Story::of(committed.as_deref(), committed.as_deref(), &[step]);
        return Told { story, messages };
    };
    for (at, then) in texts.iter().enumerate() {
        if then.point.moment == Moment::Before {
            messages.push(then.point.clone());
        }
        let next = texts.get(at + 1);
        let ends = next.map(|next| next.point.taken_at);
        steps.push(Step {
            turn: messages.len().checked_sub(1),
            hand: whose(&then.point, next.map(|next| &next.point)),
            by_hand: saved
                .iter()
                .any(|at| *at > then.point.taken_at && ends.is_none_or(|ends| *at <= ends)),
            edits: patches(Some(then.point.taken_at), ends),
            text: next.map_or_else(|| now.clone(), |next| next.text.clone()),
        });
    }
    Told {
        story: Story::of(committed.as_deref(), first.text.as_deref(), &steps),
        messages,
    }
}
