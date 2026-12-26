use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use ade_core::{
    AgentStatus, EventBus, EventId, GoBack, ProjectId, TaskSession, TraceEvent, TraceKind,
    TracePayload, UserReply,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, error::SendError, unbounded_channel};
use tokio::sync::{Mutex, oneshot};
use tokio::time::{Instant, timeout_at};

use super::Live;
use super::gates::Checks;
use super::hushed::learns_from;
use super::keeper::Told;
use super::neighbours::{Neighbours, Seen};
use crate::event::HookKind;
use crate::server::Incoming;
use crate::supervisor::{Ended, Kept, News, Part, keep_up};

const MISSED: &str = "Usta missed a moment of this chat";
const MISSED_WHAT: &str = "Something Claude Code told could not be read. The terminal has it all.";

pub(super) struct Desk {
    pub(super) bus: EventBus,
    pub(super) checks: Checks,
    pub(super) news: News,
    pub(super) neighbours: Neighbours,
}

pub(super) enum Errand {
    Hook(Box<Incoming>),
    Window(Arc<TaskSession>),
    Reply(Arc<UserReply>),
    GoBack(Arc<GoBack>),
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
    pub(super) fn of(session: &TaskSession, neighbours: &Neighbours) -> Self {
        let seen: Arc<Seen> = Arc::default();
        neighbours.moves_in(session.id, session.project_root.clone(), Arc::clone(&seen));
        Self {
            folder: session.project_root.clone(),
            project: session.project_id,
            live: Arc::new(Mutex::new(Live::new(session.clone()))),
            seen,
            queue: None,
            worker: None,
        }
    }

    pub(super) fn learns_of(&mut self, session: &TaskSession, neighbours: &Neighbours) {
        self.project = session.project_id;
        if self.folder != session.project_root {
            self.folder.clone_from(&session.project_root);
            neighbours.moves_in(session.id, self.folder.clone(), Arc::clone(&self.seen));
        }
    }

    pub(super) fn is_watched(&self) -> bool {
        self.seen.is_watched()
    }

    pub(super) fn has_a_queue(&self) -> bool {
        self.queue.as_ref().is_some_and(|queue| !queue.is_closed())
    }

    pub(super) fn give(&mut self, errand: Errand, desk: &Arc<Desk>) {
        if errand.begins_work() {
            self.seen.will_begin();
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
    if live.at_hand.is_some() {
        desk.bus.publish_trace(live.missed_something());
    }
    live.settle_what_was_at_hand(&desk.bus);
    seen.is_busy(false);
    loop {
        let errand = match live.wakes_at() {
            None => errands.recv().await,
            Some(at) => match timeout_at(at, errands.recv()).await {
                Ok(errand) => errand,
                Err(_) => {
                    live.wakes(&desk.bus);
                    continue;
                }
            },
        };
        let Some(mut errand) = errand else {
            break;
        };
        if errand.begins_work() {
            seen.begins();
        }
        seen.is_busy(true);
        learns_from(&mut errand, &live.session.project_root, &desk.bus).await;
        live.does(errand, &desk).await;
        live.marks_whose_the_files_are();
        seen.is_busy(false);
        let works = live.session.agent_status == AgentStatus::Working;
        seen.stands(live.is_at_work(), works || live.is_at_work());
        if live.session.agent_status.is_ended() && errands.is_empty() {
            errands.close();
        }
    }
    Ended::Done
}

impl Live {
    fn wakes_at(&self) -> Option<Instant> {
        let thinks = self.turns_to_thinking_at();
        thinks.into_iter().chain(self.runs_for_sure_at()).min()
    }

    fn wakes(&mut self, bus: &EventBus) {
        let now = Instant::now();
        if self.turns_to_thinking_at().is_some_and(|at| at <= now) {
            self.thinks_again(bus);
        }
        self.takes_it_for_running(now, bus);
    }

    fn missed_something(&self) -> TraceEvent {
        let session = self.session.id;
        let text = MISSED_WHAT.to_owned();
        self.trace(TraceKind::Error, MISSED)
            .with_id(EventId::derived(session, MISSED))
            .with_payload(TracePayload::Text { text })
            .finished()
    }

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
                    UserReply::AsksInTerminal { .. }
                        | UserReply::AnsweredInTerminal { .. }
                        | UserReply::Phone { .. }
                );
                if !is_from_the_screen {
                    self.asked_lately = Some(Instant::now());
                }
                self.reply(&reply, bus);
            }
            Errand::GoBack(wanted) => {
                self.go_back(&wanted, desk.neighbours.clone(), &desk.checks, bus);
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
