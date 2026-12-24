use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

use ade_core::{AgentStatus, EventBus, GoBack, ProjectId, TaskSession, UserReply};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, error::SendError, unbounded_channel};
use tokio::sync::{Mutex, oneshot};

use super::Live;
use super::gates::Checks;
use super::keeper::Told;
use crate::event::HookKind;
use crate::server::Incoming;
use crate::supervisor::{Ended, Kept, News, Part, keep_up};

pub(super) struct Desk {
    pub(super) bus: EventBus,
    pub(super) checks: Checks,
    pub(super) news: News,
}

pub(super) enum Errand {
    Hook(Box<Incoming>),
    Window(Arc<TaskSession>),
    Reply(Arc<UserReply>),
    GoBack(Arc<GoBack>, Vec<PathBuf>),
    Files(Told),
    AreYouThere(oneshot::Sender<()>),
    Round,
    Goodbye,
}

impl Errand {
    fn begins_work(&self) -> bool {
        let Errand::Hook(message) = self else {
            return false;
        };
        let (Incoming::Event { event, .. } | Incoming::Ask { event, .. }) = &**message else {
            return false;
        };
        matches!(
            event.kind,
            HookKind::UserPromptSubmit { .. } | HookKind::PreToolUse(_) | HookKind::SubagentStart
        )
    }
}

#[derive(Default)]
struct Seen {
    is_at_work: AtomicBool,
    is_watched: AtomicBool,
    beginnings: AtomicUsize,
    is_busy: AtomicBool,
    done: AtomicU64,
}

impl Seen {
    fn moves_on(&self, last: &AtomicU64) -> bool {
        let done = self.done.load(Ordering::SeqCst);
        let has_moved = last.swap(done, Ordering::SeqCst) != done;
        has_moved || !self.is_busy.load(Ordering::SeqCst)
    }
}

type Errands = Arc<Mutex<UnboundedReceiver<Errand>>>;

pub(super) struct Room {
    pub(super) folder: PathBuf,
    pub(super) project: Option<ProjectId>,
    live: Arc<Mutex<Live>>,
    seen: Arc<Seen>,
    queue: Option<UnboundedSender<Errand>>,
    worker: Option<Kept>,
}

impl Room {
    pub(super) fn of(session: &TaskSession) -> Self {
        Self {
            folder: session.project_root.clone(),
            project: session.project_id,
            live: Arc::new(Mutex::new(Live::new(session.clone()))),
            seen: Arc::default(),
            queue: None,
            worker: None,
        }
    }

    pub(super) fn is_at_work(&self) -> bool {
        self.seen.is_at_work.load(Ordering::SeqCst)
            || self.seen.beginnings.load(Ordering::SeqCst) > 0
    }

    pub(super) fn is_watched(&self) -> bool {
        self.seen.is_watched.load(Ordering::SeqCst)
    }

    pub(super) fn has_a_queue(&self) -> bool {
        self.queue.as_ref().is_some_and(|queue| !queue.is_closed())
    }

    pub(super) fn give(&mut self, errand: Errand, desk: &Arc<Desk>) {
        if errand.begins_work() {
            self.seen.beginnings.fetch_add(1, Ordering::SeqCst);
        }
        let errand = match &self.queue {
            Some(queue) => match queue.send(errand) {
                Ok(()) => return,
                Err(SendError(errand)) => errand,
            },
            None => errand,
        };
        let (queue, errands) = unbounded_channel();
        let _ = queue.send(errand);
        self.queue = Some(queue);
        self.worker = Some(self.set_to_work(errands, desk));
    }

    fn set_to_work(&self, errands: UnboundedReceiver<Errand>, desk: &Arc<Desk>) -> Kept {
        let errands: Errands = Arc::new(Mutex::new(errands));
        let (live, seen, news) = (
            Arc::clone(&self.live),
            Arc::clone(&self.seen),
            desk.news.clone(),
        );
        let desk = Arc::clone(desk);
        let (watched, last) = (Arc::clone(&self.seen), AtomicU64::new(u64::MAX));
        let pulse = move || std::future::ready(watched.moves_on(&last));
        keep_up(Part::Session, news, pulse, move || {
            work(
                Arc::clone(&live),
                Arc::clone(&errands),
                Arc::clone(&seen),
                Arc::clone(&desk),
            )
        })
    }

    pub(super) fn leave(mut self, desk: &Arc<Desk>) {
        self.give(Errand::Goodbye, desk);
        if let Some(worker) = self.worker.take() {
            worker.leave_alone();
        }
    }
}

async fn work(live: Arc<Mutex<Live>>, errands: Errands, seen: Arc<Seen>, desk: Arc<Desk>) -> Ended {
    let mut live = live.lock().await;
    let mut errands = errands.lock().await;
    live.settle_what_was_at_hand(&desk.bus);
    seen.is_busy.store(false, Ordering::SeqCst);
    while let Some(errand) = errands.recv().await {
        if errand.begins_work() {
            seen.beginnings.fetch_sub(1, Ordering::SeqCst);
            seen.is_at_work.store(true, Ordering::SeqCst);
        }
        seen.is_busy.store(true, Ordering::SeqCst);
        live.does(errand, &desk).await;
        seen.done.fetch_add(1, Ordering::SeqCst);
        seen.is_busy.store(false, Ordering::SeqCst);
        let works = live.session.agent_status == AgentStatus::Working;
        seen.is_at_work.store(live.is_at_work(), Ordering::SeqCst);
        seen.is_watched
            .store(works || live.is_at_work(), Ordering::SeqCst);
        if live.session.agent_status.is_ended() && errands.is_empty() {
            errands.close();
        }
    }
    Ended::Done
}

impl Live {
    fn settle_what_was_at_hand(&mut self, bus: &EventBus) {
        if let Some(before) = self.at_hand.take() {
            self.settle(&before, bus);
        }
    }

    async fn does(&mut self, errand: Errand, desk: &Desk) {
        let bus = &desk.bus;
        self.at_hand = Some(self.session.clone());
        match errand {
            Errand::Hook(message) => self.take(*message, &desk.checks, bus).await,
            Errand::Window(told) => {
                self.learn(&told, bus);
                self.leave_if_ended(bus);
                self.at_hand = None;
            }
            Errand::Reply(reply) => {
                let is_from_the_screen = matches!(
                    &*reply,
                    UserReply::AsksInTerminal { .. } | UserReply::AnsweredInTerminal { .. }
                );
                if !is_from_the_screen {
                    self.asked_lately = Some(Instant::now());
                }
                self.reply(&reply, bus);
            }
            Errand::GoBack(wanted, others_at_work) => {
                self.go_back(&wanted, others_at_work, &desk.checks, bus);
            }
            Errand::Files(Told::WentBack(fact)) => self.brought_back = Some(fact),
            Errand::Files(Told::NotKept(reason)) => self.files_are_not_kept(reason, bus),
            Errand::AreYouThere(asked) => {
                let _ = asked.send(());
            }
            Errand::Round => {
                let now = Instant::now();
                self.notice_silent_subagents(now, bus);
                self.notice_silence(now, bus);
            }
            Errand::Goodbye => self.let_go(),
        }
        self.settle_what_was_at_hand(bus);
    }
}

#[cfg(test)]
mod tests;
