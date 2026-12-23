use std::path::PathBuf;
use std::time::Duration;

use ade_core::{CheckpointNews, EventBus, GoBack, SessionId, WentBack};
use ade_git::{Checkpoints, GitError};

use super::asks::Answer;
use super::turn::Turn;
use super::{Live, brief};
use crate::report::reports_in;

const LONGEST_WAIT: Duration = Duration::from_millis(1_500);
const AT_WORK: &str = "The agent is still at work. Stop it first, then bring the files back.";
const NO_REPOSITORY: &str =
    "This folder has no git repository, so its files cannot be brought back.";
const SHOWN: usize = 8;

fn reason(error: &GitError) -> String {
    match error {
        GitError::NotARepository(_) => NO_REPOSITORY.to_owned(),
        other => other.to_string(),
    }
}

impl Live {
    pub(super) fn keep_files(&mut self, prompt: &str, answer: Answer, bus: &EventBus) {
        let told = self.brought_back.take();
        let told = told.map(|fact| brief::context("UserPromptSubmit", &fact));
        if reports_in(prompt).is_some() {
            let _ = answer.send(told);
            return;
        }
        let (session, folder) = (self.session.id, self.session.project_root.clone());
        let (note, bus) = (prompt.to_owned(), bus.clone());
        tokio::spawn(async move {
            let mut taking = tokio::task::spawn_blocking(move || taken(session, &folder, &note));
            let quick = tokio::time::timeout(LONGEST_WAIT, &mut taking).await;
            let _ = answer.send(told);
            let news = match quick {
                Ok(news) => news,
                Err(_) => taking.await,
            };
            if let Ok(news) = news {
                bus.publish_checkpoint(session, news);
            }
        });
    }

    pub(super) fn go_back(&mut self, wanted: &GoBack, bus: &EventBus, done: Returned) {
        let session = self.session.id;
        if self.turn != Turn::Over || self.crew.line().is_some() {
            let reason = AT_WORK.to_owned();
            bus.publish_checkpoint(session, CheckpointNews::Refused { reason });
            return;
        }
        let folder = self.session.project_root.clone();
        let (id, bus) = (wanted.checkpoint.clone(), bus.clone());
        tokio::spawn(async move {
            let going = tokio::task::spawn_blocking(move || {
                Checkpoints::of(&folder, &session.to_string())?.go_back(&id)
            });
            let news = match going.await {
                Ok(Ok(went)) => {
                    let _ = done.send((session, fact(&went)));
                    CheckpointNews::WentBack(went)
                }
                Ok(Err(error)) => CheckpointNews::Refused {
                    reason: reason(&error),
                },
                Err(error) => CheckpointNews::Refused {
                    reason: error.to_string(),
                },
            };
            bus.publish_checkpoint(session, news);
        });
    }
}

pub(super) type Returned = tokio::sync::mpsc::UnboundedSender<(SessionId, String)>;

pub(super) fn forget(session: SessionId, folder: PathBuf) {
    tokio::task::spawn_blocking(move || {
        let kept = Checkpoints::of(&folder, &session.to_string());
        if let Err(error) = kept.and_then(|kept| kept.forget()) {
            tracing::debug!(%error, "the checkpoints of a deleted session stay");
        }
    });
}

fn taken(session: SessionId, folder: &std::path::Path, note: &str) -> CheckpointNews {
    let taking = Checkpoints::of(folder, &session.to_string()).and_then(|kept| kept.take(note));
    match taking {
        Ok(checkpoint) => CheckpointNews::Taken(checkpoint),
        Err(error) => CheckpointNews::NotTaken {
            reason: reason(&error),
        },
    }
}

fn fact(went: &WentBack) -> String {
    let paths: Vec<&str> = went
        .written
        .iter()
        .chain(&went.removed)
        .map(String::as_str)
        .collect();
    let shown = paths[..paths.len().min(SHOWN)].join(", ");
    let more = match paths.len().saturating_sub(SHOWN) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!(
        "The person brought the files of this folder back to an earlier state through Usta. \
         Changed on disk since you last looked: {shown}{more}."
    )
}
