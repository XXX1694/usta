use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusQueue, EventBus, QueueSend, SendState, SendWhy, SessionId, Store,
    StoreError, TaskSession, TerminalId, TraceKind, TracePayload, enclosed, time,
};
use ade_terminal::Why;
use chrono::{DateTime, Utc};
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use crate::seats::{Seat, Seats};

pub(crate) const HEARD_WITHIN: Duration = Duration::from_secs(20);
const BEFORE_ENTER: Duration = Duration::from_millis(150);
const ENTER: &[u8] = b"\r";
const ESCAPE: &[u8] = b"\x1b";
const MENU_CLOSES: Duration = Duration::from_millis(250);
const LAST_WORDS: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Delivered {
    Heard(DateTime<Utc>),
    Before(DateTime<Utc>),
    NotFree,
    NotHeard,
    NotKept(String),
}

#[derive(Clone)]
pub(crate) struct Desk {
    pub(crate) store: Arc<Store>,
    pub(crate) bus: EventBus,
    pub(crate) seats: Arc<Seats>,
    pub(crate) patience: Duration,
}

fn why(send: SendWhy) -> Why {
    match send {
        SendWhy::Task => Why::Task,
        SendWhy::Mend => Why::Mend,
        SendWhy::Reset => Why::Reset,
        SendWhy::Repair => Why::Repair,
        SendWhy::Said => Why::Said,
    }
}

fn squeezed(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

fn is_of(event: &BusEvent, session: SessionId) -> bool {
    matches!(event, BusEvent::Trace(row)
        if row.session_id == session && row.kind == TraceKind::Prompt)
}

impl Desk {
    pub(crate) async fn asks<T: Send + 'static>(
        &self,
        ask: impl FnOnce(&Store) -> Result<T, StoreError> + Send + 'static,
    ) -> Result<T, String> {
        let store = Arc::clone(&self.store);
        let asked = spawn_blocking(move || ask(&store)).await;
        let asked = asked.map_err(|error| error.to_string())?;
        asked.map_err(|error| error.to_string())
    }

    async fn keeps(&self, send: &QueueSend) -> Result<(), String> {
        let send = send.clone();
        self.asks(move |store| store.keep_send(&send)).await
    }

    pub(super) async fn was_told(
        &self,
        session: &TaskSession,
        words: &str,
        since: DateTime<Utc>,
    ) -> bool {
        let Some(transcript) = session.transcript.clone() else {
            return false;
        };
        let words = words.to_owned();
        let told = spawn_blocking(move || ade_bridge::was_told(&transcript, &words, since)).await;
        match told {
            Ok(Ok(was_told)) => was_told,
            Ok(Err(error)) => {
                tracing::warn!(%error, "the conversation cannot be read");
                false
            }
            Err(_) => false,
        }
    }

    pub(super) fn seat_of(&self, session: &TaskSession, terminal: TerminalId) -> Option<Arc<Seat>> {
        let is_resting = !matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
        let seat = self.seats.seat(terminal);
        seat.filter(|seat| is_resting && seat.is_free_for_a_message())
    }

    fn is_said(&self, told: &str, words: &str) -> bool {
        let told = squeezed(told);
        let with_a_key_hidden = || self.bus.hidden().veiled(words);
        told == squeezed(words) || with_a_key_hidden().is_some_and(|it| squeezed(&it) == told)
    }

    async fn hears(&self, prompts: &mut BusQueue, words: &str) -> DateTime<Utc> {
        loop {
            let row = match prompts.recv().await {
                Some(BusEvent::Trace(row)) => row,
                Some(_) => continue,
                None => return std::future::pending().await,
            };
            if matches!(&row.payload, TracePayload::Text { text } if self.is_said(text, words)) {
                return row.started_at;
            }
        }
    }

    async fn is_gone(&self, seat: &Seat) {
        seat.has_ended(&self.seats.changes).await;
        sleep(LAST_WORDS).await;
    }

    async fn closes_the_menu(&self, terminal: TerminalId) {
        let seat = self.seats.seat(terminal);
        let shows_a_menu = |seat: &Arc<Seat>| seat.is_live() && !seat.is_free_for_a_message();
        if let Some(seat) = seat.filter(shows_a_menu) {
            seat.writes(ESCAPE.to_vec(), Why::Reset);
            sleep(MENU_CLOSES).await;
        }
    }

    async fn ends(
        &self,
        mut send: QueueSend,
        state: SendState,
        at: DateTime<Utc>,
    ) -> Result<Delivered, String> {
        send.state = state;
        send.heard_at = state.is_settled().then_some(at);
        self.keeps(&send).await?;
        Ok(match state.is_settled() {
            true => Delivered::Heard(at),
            false => Delivered::NotHeard,
        })
    }

    async fn types(
        &self,
        planned: QueueSend,
        words: &str,
        terminal: TerminalId,
        session: &TaskSession,
    ) -> Result<Delivered, String> {
        let key = planned.key.clone();
        let known = self.asks(move |store| store.send(&key)).await?;
        let mut send = known.unwrap_or(planned);
        if send.state.is_settled() {
            let heard = send.heard_at.or(send.typed_at);
            return Ok(Delivered::Before(heard.unwrap_or(send.planned_at)));
        }
        if let Some(typed) = send.typed_at
            && self.was_told(session, words, typed).await
        {
            return self.ends(send, SendState::Heard, typed).await;
        }
        if send.why == SendWhy::Reset {
            self.closes_the_menu(terminal).await;
        }
        let Some(seat) = self.seat_of(session, terminal) else {
            return Ok(Delivered::NotFree);
        };
        let id = session.id;
        let mut prompts = self.bus.queue(move |event| is_of(event, id));
        let typed = time::now();
        (send.state, send.typed_at) = (SendState::Typed, Some(typed));
        self.keeps(&send).await?;
        let why = why(send.why);
        let whole = match enclosed::ends_in_a_mention(words) {
            true => format!("{words} "),
            false => words.to_owned(),
        };
        if !seat.pastes(&whole, why) {
            return Ok(Delivered::NotFree);
        }
        sleep(BEFORE_ENTER).await;
        seat.writes(ENTER.to_vec(), why);
        let heard = tokio::select! {
            biased;
            heard = self.hears(&mut prompts, words) => Some(heard),
            () = self.is_gone(&seat) => None,
            () = sleep(self.patience) => None,
        };
        if let Some(heard) = heard {
            return self.ends(send, SendState::Heard, heard).await;
        }
        let state = match self.was_told(session, words, typed).await {
            true => SendState::Heard,
            false => SendState::Typed,
        };
        self.ends(send, state, time::now()).await
    }

    pub(crate) async fn delivers(
        &self,
        planned: QueueSend,
        words: &str,
        terminal: TerminalId,
        session: &TaskSession,
    ) -> Delivered {
        let typed = self.types(planned, words, terminal, session).await;
        typed.unwrap_or_else(Delivered::NotKept)
    }
}

#[cfg(test)]
mod tests;
