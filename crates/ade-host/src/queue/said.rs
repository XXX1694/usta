use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Going, QueueSend, SendState, SendWhy, SessionId, Stage, Store,
    StoreError, TaskSession, TerminalId, TraceEvent, TraceKind, TracePayload, time,
};
use ade_words::Told;
use chrono::{DateTime, Utc};

use super::Word;
use super::deliver::{Delivered, Desk};
use super::drive::{Drive, said};
use crate::launch::{About, From};
use crate::own_words::OwnWords;

pub(crate) enum Carried {
    Nothing,
    Heard(DateTime<Utc>),
    CameBack,
    NotTaken(Going),
}

fn send_of(going: &Going) -> QueueSend {
    QueueSend {
        key: format!("said:{}", going.key),
        task_id: None,
        run: 0,
        why: SendWhy::Said,
        state: SendState::Planned,
        prompt_id: None,
        planned_at: going.since,
        typed_at: None,
        heard_at: None,
    }
}

fn takes_messages(session: &TaskSession) -> bool {
    let rests = matches!(
        session.agent_status,
        AgentStatus::Idle | AgentStatus::ReadyForReview | AgentStatus::GateFailed
    );
    rests && session.trouble.is_none()
}

pub(crate) fn picks_up_the_messages(store: &Store) -> Result<(), StoreError> {
    for (id, unsent) in store.unsent()? {
        let Some(going) = unsent.going else {
            continue;
        };
        let transcript = store.session(id)?.and_then(|session| session.transcript);
        let was_told = transcript.is_some_and(|transcript| {
            ade_bridge::was_told(&transcript, &going.text, going.since).unwrap_or_default()
        });
        match was_told {
            true => store.message_arrived(id)?,
            false => store.message_turns_back(id)?,
        }
    }
    Ok(())
}

impl Desk {
    async fn carries(
        &self,
        session: &TaskSession,
        terminal: TerminalId,
    ) -> Result<Carried, String> {
        let id = session.id;
        if self.seat_of(session, terminal).is_none() {
            return Ok(Carried::Nothing);
        }
        let sets_off = self.asks(move |store| store.message_sets_off(id, time::now()));
        let Some(going) = sets_off.await? else {
            return Ok(Carried::Nothing);
        };
        let words = OwnWords::put_ahead_by_the_person(&going);
        let how = self
            .delivers(send_of(&going), &words, terminal, session)
            .await;
        match how {
            Delivered::Heard(at) | Delivered::Before(at) => {
                self.asks(move |store| store.message_arrived(id)).await?;
                Ok(Carried::Heard(at))
            }
            Delivered::NotFree => {
                self.asks(move |store| store.message_turns_back(id)).await?;
                Ok(Carried::CameBack)
            }
            Delivered::NotHeard | Delivered::NotKept(_) => {
                self.asks(move |store| store.messages_wait_for_the_person(id))
                    .await?;
                Ok(Carried::NotTaken(going))
            }
        }
    }
}

impl Drive {
    fn does_anybody_look(&self) -> bool {
        *self.grounds.windows.borrow() > 0
    }

    fn agent_of(&self, session: SessionId) -> Option<TerminalId> {
        let is_an_agent = |about: About| matches!(about.from, From::Agent(..));
        let all = self.desk.seats.seen().into_iter();
        let mut own = all.filter(|seen| seen.session == Some(session) && seen.ended.is_none());
        let agent = own.find(|seen| {
            let about = serde_json::from_value(seen.about.clone());
            about.is_ok_and(is_an_agent)
        });
        agent.map(|seen| seen.terminal)
    }

    fn is_at_a_task(&self, session: SessionId) -> bool {
        let mut own = self
            .tasks
            .iter()
            .filter(|task| task.session_id == Some(session));
        own.any(|task| !task.step.is_over())
    }

    fn may_carry_to(&self, id: SessionId) -> Option<Arc<TaskSession>> {
        let session = self.sessions.get(&id).filter(|it| takes_messages(it))?;
        let carried = self.carried.get(&id);
        let has_rested = carried.is_none_or(|last| match last {
            Some(heard) => session.rested_at.is_some_and(|rested| rested >= *heard),
            None => false,
        });
        (has_rested && !self.is_at_a_task(id)).then(|| Arc::clone(session))
    }

    pub(super) async fn says_what_waits(&mut self) {
        if self.does_anybody_look() || self.desk.seats.live().is_empty() {
            return;
        }
        let waiting = match self.desk.asks(Store::unsent).await {
            Ok(waiting) => waiting,
            Err(error) => return said(Err(error)),
        };
        for (id, _) in waiting.into_iter().filter(|(_, it)| it.may_go_on()) {
            let Some(session) = self.may_carry_to(id) else {
                continue;
            };
            let Some(terminal) = self.agent_of(id) else {
                continue;
            };
            self.carried.insert(id, None);
            let (desk, own) = (self.desk.clone(), self.own.clone());
            tokio::spawn(async move {
                let carried = desk.carries(&session, terminal).await;
                let _ = own.send(Word::Carried(id, carried));
            });
        }
    }

    pub(super) fn was_carried(&mut self, id: SessionId, carried: Result<Carried, String>) {
        self.carried.remove(&id);
        let carried = carried.unwrap_or_else(|error| {
            said(Err(error));
            Carried::Nothing
        });
        let given_back = match carried {
            Carried::Nothing | Carried::CameBack => return,
            Carried::Heard(at) => {
                self.carried.insert(id, Some(at));
                return;
            }
            Carried::NotTaken(going) => going.text,
        };
        let row = TraceEvent::new(
            id,
            Stage::Direct,
            "usta",
            TraceKind::Error,
            Told::MessageNotTaken,
        );
        let row = row.with_payload(TracePayload::Text { text: given_back });
        self.desk
            .bus
            .publish(BusEvent::Trace(Arc::new(row.finished())));
    }
}
