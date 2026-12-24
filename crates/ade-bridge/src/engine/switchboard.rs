use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, BusQueue, EventBus, GoBack, SessionId, TaskSession};
use tokio::sync::mpsc::UnboundedReceiver;

use super::gates::Checks;
use super::keeper;
use super::room::{Desk, Errand, Room};
use crate::server::Incoming;
use crate::supervisor::News;

const ROUND: Duration = Duration::from_secs(30);

pub(crate) struct Engine {
    desk: Arc<Desk>,
    rooms: HashMap<SessionId, Room>,
    swept: HashSet<PathBuf>,
    heard: BusQueue,
    incoming: UnboundedReceiver<Incoming>,
}

fn is_for_the_rooms(event: &BusEvent) -> bool {
    matches!(
        event,
        BusEvent::Session(_)
            | BusEvent::Reply(_)
            | BusEvent::GoBack(_)
            | BusEvent::ProjectRemoved(_)
            | BusEvent::SessionDeleted(_)
    )
}

impl Engine {
    pub(crate) fn new(
        bus: EventBus,
        checks: Checks,
        news: News,
        incoming: UnboundedReceiver<Incoming>,
    ) -> Self {
        Self {
            heard: bus.queue(is_for_the_rooms),
            desk: Arc::new(Desk { bus, checks, news }),
            rooms: HashMap::new(),
            swept: HashSet::new(),
            incoming,
        }
    }

    pub(crate) async fn run(&mut self) {
        let mut rounds = tokio::time::interval(ROUND);
        rounds.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                biased;
                heard = self.heard.recv() => {
                    let Some(heard) = heard else { break };
                    self.hear(heard);
                }
                message = self.incoming.recv() => {
                    let Some(message) = message else { break };
                    while let Some(heard) = self.heard.try_recv() {
                        self.hear(heard);
                    }
                    #[cfg(test)]
                    if matches!(message, Incoming::Hang(None)) {
                        std::future::pending::<()>().await;
                    }
                    self.hand_out(message);
                }
                _ = rounds.tick() => {
                    for room in self.rooms.values_mut().filter(|room| room.is_watched()) {
                        room.give(Errand::Round, &self.desk);
                    }
                }
            }
        }
    }

    fn give(&mut self, session: SessionId, errand: Errand) {
        match self.rooms.get_mut(&session) {
            Some(room) => room.give(errand, &self.desk),
            None => tracing::debug!(%session, "a hook named a session Usta does not know"),
        }
    }

    fn hear(&mut self, heard: BusEvent) {
        match heard {
            BusEvent::Session(session) => match self.rooms.get_mut(&session.id) {
                Some(room) => {
                    room.folder.clone_from(&session.project_root);
                    room.project = session.project_id;
                    room.give(Errand::Window(session), &self.desk);
                }
                None => self.meet(&session),
            },
            BusEvent::Reply(reply) => self.give(reply.session_id(), Errand::Reply(reply)),
            BusEvent::GoBack(wanted) => self.go_back(wanted),
            BusEvent::SessionDeleted(gone) => self.forget(|id, _| *id == gone),
            BusEvent::ProjectRemoved(gone) => self.forget(|_, room| room.project == Some(gone)),
            _ => {}
        }
    }

    fn hand_out(&mut self, message: Incoming) {
        match message {
            Incoming::AreYouThere { session, answer } => {
                let room = session.and_then(|session| self.rooms.get_mut(&session));
                match room.filter(|room| room.has_a_queue()) {
                    Some(room) => room.give(Errand::AreYouThere(answer), &self.desk),
                    None => {
                        let _ = answer.send(());
                    }
                }
            }
            Incoming::Files { session, told } => self.give(session, Errand::Files(told)),
            #[cfg(test)]
            Incoming::Fall(None) => panic!("a test dropped the engine"),
            message => {
                if let Some(session) = message.session() {
                    self.give(session, Errand::Hook(Box::new(message)));
                }
            }
        }
    }

    fn meet(&mut self, session: &TaskSession) {
        let folder = session.project_root.clone();
        if self.swept.insert(folder.clone()) {
            keeper::sweep(folder);
        }
        self.rooms.insert(session.id, Room::of(session));
    }

    fn go_back(&mut self, wanted: Arc<GoBack>) {
        let others = self
            .rooms
            .iter()
            .filter(|(id, room)| **id != wanted.session_id && room.is_at_work());
        let others_at_work = others.map(|(_, room)| room.folder.clone()).collect();
        self.give(wanted.session_id, Errand::GoBack(wanted, others_at_work));
    }

    fn forget(&mut self, is_gone: impl Fn(&SessionId, &Room) -> bool) {
        for (id, room) in self.rooms.extract_if(|id, room| is_gone(id, room)) {
            keeper::forget(id, room.folder.clone());
            room.leave(&self.desk);
        }
    }
}
