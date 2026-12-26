mod known;
mod look;
mod menu;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, BusQueue, EventBus, PhoneNews, SessionId, UserReply};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{MissedTickBehavior, interval};

use crate::awake::Need;
use crate::seats::Seats;
use known::Known;

const LOOKS_EVERY: Duration = Duration::from_millis(500);

pub(crate) struct Phone {
    pub(crate) need: watch::Receiver<Need>,
    looks: JoinHandle<()>,
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.looks.abort();
    }
}

struct Desk {
    bus: EventBus,
    seats: Arc<Seats>,
    heard: BusQueue,
    known: HashMap<SessionId, Known>,
    need: watch::Sender<Need>,
}

fn is_about_the_phone(event: &BusEvent) -> bool {
    match event {
        BusEvent::Session(_) | BusEvent::SessionDeleted(_) => true,
        BusEvent::Trace(row) => row.is_a_card(),
        _ => false,
    }
}

impl Phone {
    pub(crate) fn beside(bus: &EventBus, seats: &Arc<Seats>) -> Self {
        let (need, needs) = watch::channel(Need::default());
        let desk = Desk {
            bus: bus.clone(),
            seats: Arc::clone(seats),
            heard: bus.queue(is_about_the_phone),
            known: HashMap::new(),
            need,
        };
        Self {
            need: needs,
            looks: tokio::spawn(desk.sits()),
        }
    }
}

impl Desk {
    async fn sits(mut self) {
        let mut looks = interval(LOOKS_EVERY);
        looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let has_something_to_see = self.known.values().any(Known::is_to_be_looked_at);
            tokio::select! {
                event = self.heard.recv() => match event {
                    Some(event) => self.learns(event),
                    None => return,
                },
                _ = looks.tick(), if has_something_to_see => self.looks_round().await,
            }
            self.needs_the_mac_awake();
        }
    }

    fn learns(&mut self, event: BusEvent) {
        match event {
            BusEvent::Session(session) if session.agent_status.is_ended() => {
                self.known.remove(&session.id);
            }
            BusEvent::Session(session) => match self.known.get_mut(&session.id) {
                Some(known) => known.learns(session),
                None => {
                    self.known.insert(session.id, Known::of(session));
                }
            },
            BusEvent::SessionDeleted(id) => {
                self.known.remove(&id);
            }
            BusEvent::Trace(row) => {
                if let Some(known) = self.known.get_mut(&row.session_id) {
                    known.learns_of_a_card(&row);
                }
            }
            _ => {}
        }
    }

    async fn looks_round(&mut self) {
        for (id, known) in &mut self.known {
            if !known.is_to_be_looked_at() {
                continue;
            }
            let seat = self.seats.agent_of(*id);
            for news in known.looks_at(seat.as_deref()).await {
                self.bus.publish_reply(news);
            }
        }
    }

    fn needs_the_mac_awake(&self) {
        let waits = self.known.values().any(Known::waits_for_an_answer);
        let now = match waits {
            true => Need::Works,
            false => Need::Nothing,
        };
        let is_news = |known: &mut Need| std::mem::replace(known, now) != now;
        self.need.send_if_modified(is_news);
    }
}

fn says(session: SessionId, news: PhoneNews) -> UserReply {
    UserReply::Phone {
        session_id: session,
        news,
    }
}

fn is_at_work(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Working | AgentStatus::NeedsYou)
}

#[cfg(test)]
mod tests;
