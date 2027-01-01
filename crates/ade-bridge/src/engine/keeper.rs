mod calls;
mod way_back;

pub(crate) use self::calls::a_call_begins;
pub(super) use self::way_back::WayBack;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ade_core::{
    CheckpointNews, EventBus, GoBack, Moment, SessionId, TraceKind, TracePayload, WentBack,
};
use ade_git::{Checkpoints, GitError};
use ade_words as say;
use tokio::task::JoinHandle;

use super::asks::Answer;
use super::gates::Checks;
use super::neighbours::Neighbours;
use super::turn::Turn;
use super::{Live, brief};
use crate::report::reports_in;

const LONGEST_WAIT: Duration = Duration::from_secs(5);
const LAST_MOMENT: Duration = Duration::from_millis(500);
const STILL_GOES_BACK: &str = "The person is bringing the files of this folder back to an earlier \
state through Usta, and it is not over yet. Change no file now: wait a little and read again what \
you need before you go on.";
const AT_WORK: &str = "The agent is still at work. Stop it first, then bring the files back.";
const OTHERS_AT_WORK: &str = "Another session is at work in this folder. Stop it first, then bring \
the files back.";
const NO_REPOSITORY: &str =
    "This folder has no git repository, so its files cannot be brought back.";
const NOT_KEPT: &str = "The files are not remembered before this message";
const SHOWN: usize = 8;

#[derive(Debug)]
pub(crate) enum Told {
    WentBack(String),
    NotKept(String),
}

#[derive(Default)]
pub(super) struct Hands {
    is_at_work: bool,
    was_asked: bool,
    last: Option<JoinHandle<()>>,
    ways_back: Vec<WayBack>,
}

async fn after(last: Option<JoinHandle<()>>) {
    if let Some(last) = last {
        let _ = last.await;
    }
}

fn shares_the_files(folder: &Path, other: &Path, session: SessionId) -> bool {
    let root = |folder: &Path| Checkpoints::of(folder, &session.to_string()).ok();
    let roots = root(folder).zip(root(other));
    folder == other || roots.is_some_and(|(own, other)| own.root() == other.root())
}

async fn ways_back_in(neighbours: Neighbours, session: SessionId, folder: PathBuf) -> Vec<WayBack> {
    let beside = neighbours.ways_back_beside(session);
    if beside.is_empty() {
        return Vec::new();
    }
    let here = move || {
        let here = beside
            .into_iter()
            .filter(|(other, _)| shares_the_files(&folder, other, session));
        here.map(|(_, way)| way).collect()
    };
    tokio::task::spawn_blocking(here).await.unwrap_or_default()
}

async fn nothing_goes_back(
    own: &[WayBack],
    own_is_over: bool,
    neighbours: Neighbours,
    (session, folder): (SessionId, PathBuf),
) -> bool {
    let own_is_quiet = own_is_over || way_back::closes(own, LAST_MOMENT).await;
    let beside = ways_back_in(neighbours, session, folder).await;
    way_back::give_way(&beside, LAST_MOMENT).await && own_is_quiet
}

fn told(is_quiet: bool, fact: Option<serde_json::Value>) -> Option<serde_json::Value> {
    match is_quiet {
        true => fact,
        false => Some(brief::context("UserPromptSubmit", STILL_GOES_BACK)),
    }
}

fn why_not(way: &WayBack) -> &'static str {
    match way.gave_way() {
        true => OTHERS_AT_WORK,
        false => AT_WORK,
    }
}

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

    pub(super) fn marks_whose_the_files_are(&mut self) {
        let works = self.is_at_work();
        if works == self.hands.is_at_work {
            return;
        }
        self.hands.is_at_work = works;
        let was_asked = std::mem::take(&mut self.hands.was_asked);
        let moment = match works {
            true if was_asked => return,
            true => Moment::Again,
            false => Moment::After,
        };
        let last = self.hands.last.take();
        let (session, folder) = (self.session.id, self.session.project_root.clone());
        self.hands.last = Some(tokio::spawn(async move {
            after(last).await;
            let marks = quietly("mark", move || {
                Checkpoints::of(&folder, &session.to_string())?
                    .mark(moment)
                    .map(drop)
            });
            let _ = marks.await;
        }));
    }

    pub(super) fn keep_files(
        &mut self,
        prompt: &str,
        answer: Answer,
        neighbours: &Neighbours,
        checks: &Checks,
        bus: &EventBus,
    ) {
        let fact = self.brought_back.take();
        let fact = fact.map(|fact| brief::context("UserPromptSubmit", &fact));
        let (session, folder) = (self.session.id, self.session.project_root.clone());
        let (neighbours, here) = (neighbours.clone(), folder.clone());
        let ways_back = std::mem::take(&mut self.hands.ways_back);
        if reports_in(prompt).is_some() {
            let nobody_goes_back = ways_back.is_empty() && neighbours.has_no_way_back(session);
            if nobody_goes_back {
                let _ = answer.send(fact);
                return;
            }
            tokio::spawn(async move {
                let is_quiet = nothing_goes_back(&ways_back, false, neighbours, (session, here));
                let _ = answer.send(told(is_quiet.await, fact));
            });
            return;
        }
        let (note, bus, checks) = (prompt.to_owned(), bus.clone(), checks.clone());
        let last = self.hands.last.take();
        self.hands.was_asked = true;
        self.hands.last = Some(tokio::spawn(async move {
            let begun = Arc::new(AtomicBool::new(false));
            let seen = Arc::clone(&begun);
            let mut taking = tokio::spawn(async move {
                after(last).await;
                let takes = move || taken(session, &folder, &note, &seen);
                tokio::task::spawn_blocking(takes).await
            });
            let quick = tokio::time::timeout(LONGEST_WAIT, &mut taking).await;
            begun.store(quick.is_err(), Ordering::SeqCst);
            let own_is_over = quick.is_ok();
            let is_quiet = nothing_goes_back(&ways_back, own_is_over, neighbours, (session, here));
            let _ = answer.send(told(is_quiet.await, fact));
            let news = match quick {
                Ok(news) => news,
                Err(_) => taking.await,
            };
            let Ok(Ok(Some(news))) = news else { return };
            if let CheckpointNews::NotTaken { reason } = &news {
                checks.tell_of_files(session, Told::NotKept(reason.clone()));
            }
            bus.publish_checkpoint(session, news);
        }));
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
        neighbours: Neighbours,
        checks: &Checks,
        bus: &EventBus,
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
        let mut row = self.trace(TraceKind::ToolCall, say::back::returned());
        let (wanted, bus, checks) = (wanted.clone(), bus.clone(), checks.clone());
        let last = self.hands.last.take();
        let way_back = WayBack::default();
        self.hands.ways_back.retain(WayBack::is_open);
        self.hands.ways_back.push(way_back.clone());
        neighbours.goes_back(session, way_back.clone());
        let walk = way_back.ends_with();
        self.hands.last = Some(tokio::spawn(async move {
            after(last).await;
            if neighbours.is_at_work(session) || !way_back.is_open() {
                let why = why_not(&way_back);
                drop(walk);
                bus.publish_checkpoint(session, refused(why));
                return;
            }
            let begun = way_back.clone();
            let going = tokio::task::spawn_blocking(move || {
                let kept = Checkpoints::of(&folder, &session.to_string())?;
                let shares = |other: &PathBuf| {
                    Checkpoints::of(other, &session.to_string())
                        .is_ok_and(|other| other.root() == kept.root())
                };
                if neighbours.at_work_beside(session).iter().any(shares) {
                    return Ok(Err(OTHERS_AT_WORK));
                }
                if !begun.begins() {
                    return Ok(Err(why_not(&begun)));
                }
                let points = kept.list()?;
                let to = points.iter().find(|point| point.id == wanted.checkpoint);
                let to = to.map(|point| point.taken_at);
                let seen = wanted.seen.as_deref();
                kept.go_back_as_seen(&wanted.checkpoint, seen, &wanted.leave)
                    .map(|went| Ok((went, to)))
            });
            let news = match going.await {
                Ok(Ok(Err(why))) => refused(why),
                Ok(Ok(Ok((went, to)))) => {
                    checks.tell_of_files(session, Told::WentBack(fact(&went)));
                    row.payload = TracePayload::WentBack {
                        to: to.unwrap_or(went.saved.taken_at),
                        before: went.saved.clone(),
                    };
                    bus.publish_trace(row.finished());
                    CheckpointNews::WentBack(went)
                }
                Ok(Err(error)) => CheckpointNews::Refused {
                    reason: reason(&error),
                },
                Err(error) => CheckpointNews::Refused {
                    reason: error.to_string(),
                },
            };
            drop(walk);
            bus.publish_checkpoint(session, news);
        }));
    }
}

fn quietly(
    what: &'static str,
    work: impl FnOnce() -> Result<(), GitError> + Send + 'static,
) -> JoinHandle<()> {
    tokio::task::spawn_blocking(move || match work() {
        Err(GitError::NotARepository(_) | GitError::NoFolder(_) | GitError::TakenOut(_))
        | Ok(()) => {}
        Err(error) => tracing::debug!(%error, what, "a point to go back to was not looked after"),
    })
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

fn taken(
    session: SessionId,
    folder: &Path,
    note: &str,
    begun: &AtomicBool,
) -> Option<CheckpointNews> {
    let kept = Checkpoints::of(folder, &session.to_string());
    match kept.and_then(|kept| kept.take_while(note, begun)) {
        Ok(checkpoint) => Some(CheckpointNews::Taken(checkpoint)),
        Err(GitError::TakenOut(_)) => None,
        Err(error) => Some(CheckpointNews::NotTaken {
            reason: reason(&error),
        }),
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

#[cfg(test)]
mod tests;
