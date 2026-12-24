use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use ade_core::{BusEvent, BusRecv, BusSubscription, EventBus, SessionId, TaskSession, UserReply};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use super::gates::Checks;
use super::keeper::{Teller, Told};
use super::{Live, keeper};
use crate::server::Incoming;

const ROUND: Duration = Duration::from_secs(30);

pub(crate) struct Engine {
    pub(super) bus: EventBus,
    pub(super) sessions: HashMap<SessionId, Live>,
    pub(super) teller: Teller,
    pub(super) swept: HashSet<PathBuf>,
    checks: Checks,
    subscription: BusSubscription,
    incoming: UnboundedReceiver<Incoming>,
    told: UnboundedReceiver<Told>,
    at_hand: Option<TaskSession>,
}

impl Engine {
    pub(crate) fn new(
        bus: EventBus,
        checks: Checks,
        incoming: UnboundedReceiver<Incoming>,
    ) -> Self {
        let (teller, told) = unbounded_channel();
        Self {
            subscription: bus.subscribe(),
            bus,
            sessions: HashMap::new(),
            teller,
            swept: HashSet::new(),
            checks,
            incoming,
            told,
            at_hand: None,
        }
    }

    pub(crate) async fn run(&mut self) {
        self.settle_what_was_at_hand();
        let mut rounds = tokio::time::interval(ROUND);
        rounds.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                biased;
                heard = self.subscription.recv() => {
                    if !self.hear(heard) {
                        break;
                    }
                }
                message = self.incoming.recv() => {
                    let Some(message) = message else { break };
                    while let Some(heard) = self.subscription.try_recv() {
                        self.hear(heard);
                    }
                    self.take(message).await;
                }
                Some(told) = self.told.recv() => self.learn_of_files(told),
                _ = rounds.tick() => {
                    let now = Instant::now();
                    for live in self.sessions.values_mut() {
                        live.notice_silent_subagents(now, &self.bus);
                        live.notice_silence(now, &self.bus);
                    }
                }
            }
        }
    }

    fn settle_what_was_at_hand(&mut self) {
        let Some(before) = self.at_hand.take() else {
            return;
        };
        if let Some(live) = self.sessions.get_mut(&before.id) {
            live.settle(&before, &self.bus);
        }
    }

    fn hear(&mut self, heard: BusRecv) -> bool {
        match heard {
            BusRecv::Event(BusEvent::Session(session)) => {
                match self.sessions.get_mut(&session.id) {
                    Some(live) => {
                        self.at_hand = Some(live.session.clone());
                        live.learn(&session, &self.bus);
                        live.leave_if_ended(&self.bus);
                    }
                    None => self.meet(&session),
                }
            }
            BusRecv::Event(BusEvent::Reply(reply)) => {
                if let Some(live) = self.sessions.get_mut(&reply.session_id()) {
                    self.at_hand = Some(live.session.clone());
                    if !matches!(&*reply, UserReply::AnsweredInTerminal { .. }) {
                        live.asked_lately = Some(Instant::now());
                    }
                    live.reply(&reply, &self.bus);
                    self.settle_what_was_at_hand();
                }
            }
            BusRecv::Event(BusEvent::GoBack(wanted)) => self.go_back(&wanted),
            BusRecv::Event(event @ (BusEvent::ProjectRemoved(_) | BusEvent::SessionDeleted(_))) => {
                self.forget_files(&event);
                self.forget(&event);
            }
            BusRecv::Closed => return false,
            _ => {}
        }
        self.at_hand = None;
        true
    }

    async fn take(&mut self, message: Incoming) {
        let session = match &message {
            Incoming::Event { session, .. }
            | Incoming::Ask { session, .. }
            | Incoming::Abandoned { session, .. }
            | Incoming::Status { session, .. }
            | Incoming::Checked { session, .. } => *session,
            #[cfg(test)]
            Incoming::Fall(session) => *session,
            Incoming::AreYouThere(_) => {
                if let Incoming::AreYouThere(asked) = message {
                    let _ = asked.send(());
                }
                return;
            }
        };
        let Some(live) = self.sessions.get_mut(&session) else {
            tracing::debug!(%session, "a hook named a session Usta does not know");
            return;
        };
        self.at_hand = Some(live.session.clone());
        live.take(message, &self.checks, &self.teller, &self.bus)
            .await;
        self.settle_what_was_at_hand();
    }

    pub(super) fn meet(&mut self, session: &TaskSession) {
        let folder = session.project_root.clone();
        if self.swept.insert(folder.clone()) {
            keeper::sweep(folder);
        }
        self.sessions.insert(session.id, Live::new(session.clone()));
    }
}
