use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, BusQueue, EventBus, SessionId, TaskSession};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot;
use tokio::task::JoinSet;

use super::gates::Checks;
use super::hushed;
use super::keeper;
use super::neighbours::Neighbours;
use super::recall::Recalls;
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
        recalls: Recalls,
        neighbours: Neighbours,
        incoming: UnboundedReceiver<Incoming>,
    ) -> Self {
        let heard = bus.queue(is_for_the_rooms);
        let bus = bus.not_heard_by(&heard);
        Self {
            heard,
            desk: Arc::new(Desk {
                bus,
                checks,
                news,
                neighbours,
                recalls,
            }),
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
                    room.learns_of(&session, &self.desk.neighbours);
                    room.give(Errand::Window(session), &self.desk);
                }
                None => self.meet(&session),
            },
            BusEvent::Reply(reply) => self.give(reply.session_id(), Errand::Reply(reply)),
            BusEvent::GoBack(wanted) => self.give(wanted.session_id, Errand::GoBack(wanted)),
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
            Incoming::Everybody(answer) => self.ask_everybody(answer),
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

    fn ask_everybody(&mut self, answer: oneshot::Sender<()>) {
        let mut asked = JoinSet::new();
        for room in self.rooms.values_mut().filter(|room| room.has_a_queue()) {
            let (done, over) = oneshot::channel();
            room.give(Errand::AreYouThere(done), &self.desk);
            asked.spawn(over);
        }
        tokio::spawn(async move {
            while asked.join_next().await.is_some() {}
            let _ = answer.send(());
        });
    }

    fn meet(&mut self, session: &TaskSession) {
        let folder = session.project_root.clone();
        if self.swept.insert(folder.clone()) {
            hushed::learns_beside(&self.desk.bus, &folder);
            keeper::sweep(folder);
        }
        let room = Room::of(session, &self.desk.neighbours);
        self.rooms.insert(session.id, room);
    }

    fn forget(&mut self, is_gone: impl Fn(&SessionId, &Room) -> bool) {
        for (id, room) in self.rooms.extract_if(|id, room| is_gone(id, room)) {
            self.desk.neighbours.moves_out(id);
            keeper::forget(id, room.folder.clone());
            room.leave(&self.desk);
        }
    }
}

#[cfg(test)]
mod tests;
