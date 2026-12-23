use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ade_core::{CheckpointNews, EventBus, GoBack, SessionId, TraceKind, TracePayload, WentBack};
use ade_git::{Checkpoints, GitError};

use super::asks::Answer;
use super::turn::Turn;
use super::{Live, brief};
use crate::report::reports_in;

const LONGEST_WAIT: Duration = Duration::from_secs(5);
const AT_WORK: &str = "The agent is still at work. Stop it first, then bring the files back.";
const OTHERS_AT_WORK: &str = "Another session is at work in this folder. Stop it first, then bring \
the files back.";
const NO_REPOSITORY: &str =
    "This folder has no git repository, so its files cannot be brought back.";
const NOT_KEPT: &str = "The files are not remembered before this message";
const SHOWN: usize = 8;

pub(super) enum Told {
    WentBack(SessionId, String),
    NotKept(SessionId, String),
}

pub(super) type Teller = tokio::sync::mpsc::UnboundedSender<Told>;

fn reason(error: &GitError) -> String {
    match error {
        GitError::NotARepository(_) => NO_REPOSITORY.to_owned(),
        other => other.to_string(),
    }
}

impl Live {
    pub(super) fn is_at_work(&self) -> bool {
        self.turn != Turn::Over || self.crew.line().is_some()
    }

    pub(super) fn keep_files(
        &mut self,
        prompt: &str,
        answer: Answer,
        bus: &EventBus,
        teller: Option<Teller>,
    ) {
        let fact = self.brought_back.take();
        let fact = fact.map(|fact| brief::context("UserPromptSubmit", &fact));
        if reports_in(prompt).is_some() {
            let _ = answer.send(fact);
            return;
        }
        let (session, folder) = (self.session.id, self.session.project_root.clone());
        let (note, bus) = (prompt.to_owned(), bus.clone());
        tokio::spawn(async move {
            let begun = Arc::new(AtomicBool::new(false));
            let seen = Arc::clone(&begun);
            let mut taking =
                tokio::task::spawn_blocking(move || taken(session, &folder, &note, &seen));
            let quick = tokio::time::timeout(LONGEST_WAIT, &mut taking).await;
            begun.store(quick.is_err(), Ordering::SeqCst);
            let _ = answer.send(fact);
            let news = match quick {
                Ok(news) => news,
                Err(_) => taking.await,
            };
            let Ok(news) = news else { return };
            if let (CheckpointNews::NotTaken { reason }, Some(teller)) = (&news, teller) {
                let _ = teller.send(Told::NotKept(session, reason.clone()));
            }
            bus.publish_checkpoint(session, news);
        });
    }

    pub(super) fn files_are_not_kept(&mut self, reason: String, bus: &EventBus) {
        if self.not_kept.as_ref() == Some(&reason) {
            return;
        }
        let row = self
            .trace(TraceKind::Error, NOT_KEPT)
            .with_payload(TracePayload::Text {
                text: reason.clone(),
            });
        bus.publish_trace(row.finished());
        self.not_kept = Some(reason);
    }

    pub(super) fn go_back(
        &mut self,
        wanted: &GoBack,
        others_at_work: Vec<PathBuf>,
        bus: &EventBus,
        teller: Option<Teller>,
    ) {
        let session = self.session.id;
        let refused = |why: &str| CheckpointNews::Refused {
            reason: why.to_owned(),
        };
        if self.is_at_work() {
            bus.publish_checkpoint(session, refused(AT_WORK));
            return;
        }
        let folder = self.session.project_root.clone();
        let (id, bus) = (wanted.checkpoint.clone(), bus.clone());
        tokio::spawn(async move {
            let going = tokio::task::spawn_blocking(move || {
                let kept = Checkpoints::of(&folder, &session.to_string())?;
                let shares = |other: &PathBuf| {
                    Checkpoints::of(other, &session.to_string())
                        .is_ok_and(|other| other.root() == kept.root())
                };
                if others_at_work.iter().any(shares) {
                    return Ok(None);
                }
                kept.go_back(&id).map(Some)
            });
            let news = match going.await {
                Ok(Ok(None)) => CheckpointNews::Refused {
                    reason: OTHERS_AT_WORK.to_owned(),
                },
                Ok(Ok(Some(went))) => {
                    if let Some(teller) = teller {
                        let _ = teller.send(Told::WentBack(session, fact(&went)));
                    }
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

fn quietly(what: &'static str, work: impl FnOnce() -> Result<(), GitError> + Send + 'static) {
    tokio::task::spawn_blocking(move || match work() {
        Err(GitError::NotARepository(_)) | Ok(()) => {}
        Err(error) => tracing::debug!(%error, what, "a point to go back to was not looked after"),
    });
}

pub(super) fn warm_up(session: SessionId, folder: PathBuf) {
    quietly("warm up", move || {
        Checkpoints::of(&folder, &session.to_string())?.warm_up()
    });
}

pub(super) fn sweep(folder: PathBuf) {
    quietly("sweep", move || Checkpoints::sweep_the_old(&folder));
}

pub(super) fn forget(session: SessionId, folder: PathBuf) {
    quietly("forget", move || {
        Checkpoints::of(&folder, &session.to_string())?.forget()
    });
}

fn taken(session: SessionId, folder: &Path, note: &str, begun: &AtomicBool) -> CheckpointNews {
    let kept = Checkpoints::of(folder, &session.to_string());
    match kept.and_then(|kept| kept.take_while(note, begun)) {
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
    let failed = match went.failed.len() {
        0 => String::new(),
        failed => format!(" {failed} files could not be brought back."),
    };
    format!(
        "The person brought the files of this folder back to an earlier state through Usta. \
         Changed on disk since you last looked: {shown}{more}.{failed}"
    )
}
