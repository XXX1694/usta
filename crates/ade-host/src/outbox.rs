use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use ade_core::TerminalId;
use tokio::sync::Notify;

use crate::wire::ToWindow;

const MOST_WAITING: usize = 1024 * 1024;
const MOST_SAID: usize = 256;

pub(crate) enum Next {
    Say(ToWindow),
    ShowAnew(TerminalId),
    Nothing,
}

#[derive(Default)]
struct Waiting {
    said: VecDeque<ToWindow>,
    heavy: HashMap<TerminalId, usize>,
    behind: BTreeSet<TerminalId>,
    is_closed: bool,
}

#[derive(Default)]
pub(crate) struct Outbox {
    waiting: Mutex<Waiting>,
    news: Notify,
    room: Notify,
}

fn is_output_of(said: &ToWindow, terminal: TerminalId) -> bool {
    matches!(said, ToWindow::Output(own, ..) if *own == terminal)
}

impl Outbox {
    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn say(&self, said: ToWindow) {
        self.waiting().said.push_back(said);
        self.news.notify_one();
    }

    pub(crate) fn output(&self, terminal: TerminalId, seq: u64, bytes: &[u8]) {
        let mut waiting = self.waiting();
        if waiting.behind.contains(&terminal) {
            return;
        }
        let heavy = waiting.heavy.entry(terminal).or_default();
        *heavy += bytes.len();
        if *heavy > MOST_WAITING {
            waiting.heavy.remove(&terminal);
            waiting.said.retain(|said| !is_output_of(said, terminal));
            waiting.behind.insert(terminal);
        } else {
            let said = ToWindow::Output(terminal, seq, bytes.to_vec());
            waiting.said.push_back(said);
        }
        drop(waiting);
        self.news.notify_one();
    }

    pub(crate) fn shows(&self, snapshot: ToWindow, terminal: TerminalId) {
        let mut waiting = self.waiting();
        waiting.behind.remove(&terminal);
        waiting.heavy.remove(&terminal);
        waiting.said.retain(|said| !is_output_of(said, terminal));
        waiting.said.push_back(snapshot);
        drop(waiting);
        self.news.notify_one();
    }

    pub(crate) fn forgets(&self, terminal: TerminalId) {
        let mut waiting = self.waiting();
        waiting.behind.remove(&terminal);
        waiting.heavy.remove(&terminal);
        waiting.said.retain(|said| !is_output_of(said, terminal));
    }

    pub(crate) fn closes(&self) {
        self.waiting().is_closed = true;
        self.news.notify_one();
        self.room.notify_waiters();
    }

    fn is_full(&self) -> bool {
        let waiting = self.waiting();
        !waiting.is_closed && waiting.said.len() >= MOST_SAID
    }

    pub(crate) async fn has_room(&self) {
        loop {
            let leaves = self.room.notified();
            if !self.is_full() {
                return;
            }
            leaves.await;
        }
    }

    fn next(&self) -> Option<Next> {
        let mut waiting = self.waiting();
        if let Some(said) = waiting.said.pop_front() {
            if let ToWindow::Output(terminal, _, bytes) = &said
                && let Some(heavy) = waiting.heavy.get_mut(terminal)
            {
                *heavy = heavy.saturating_sub(bytes.len());
            }
            self.room.notify_waiters();
            return Some(Next::Say(said));
        }
        if let Some(terminal) = waiting.behind.first() {
            return Some(Next::ShowAnew(*terminal));
        }
        waiting.is_closed.then_some(Next::Nothing)
    }

    pub(crate) async fn comes(&self) -> Next {
        loop {
            if let Some(next) = self.next() {
                return next;
            }
            self.news.notified().await;
        }
    }
}
