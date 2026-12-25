use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use ade_core::TerminalId;
use tokio::sync::Notify;

use crate::wire::ToWindow;

const MOST_WAITING: usize = 1024 * 1024;
const MOST_IN_ONE: usize = 64 * 1024;
const MOST_SAID: usize = 256;
const MOST_UNREAD: usize = 4 * 1024;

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
    lets_go: Notify,
}

fn is_about(said: &ToWindow, terminal: TerminalId) -> bool {
    match said {
        ToWindow::Output(own, ..) | ToWindow::Exited(own, _) => *own == terminal,
        ToWindow::Snapshot(shown, _) => shown.terminal == terminal,
        _ => false,
    }
}

impl Waiting {
    fn drops_what_is_about(&mut self, terminal: TerminalId) {
        self.behind.remove(&terminal);
        self.heavy.remove(&terminal);
        self.said.retain(|said| !is_about(said, terminal));
    }

    fn adds(&mut self, terminal: TerminalId, seq: u64, bytes: &[u8]) {
        if let Some(ToWindow::Output(own, _, last)) = self.said.back_mut()
            && *own == terminal
            && last.len() + bytes.len() <= MOST_IN_ONE
        {
            last.extend_from_slice(bytes);
            return;
        }
        let said = ToWindow::Output(terminal, seq, bytes.to_vec());
        self.said.push_back(said);
    }
}

impl Outbox {
    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn say(&self, said: ToWindow) {
        let mut waiting = self.waiting();
        if waiting.is_closed {
            return;
        }
        if waiting.said.len() < MOST_UNREAD {
            waiting.said.push_back(said);
            drop(waiting);
            self.news.notify_one();
            return;
        }
        *waiting = Waiting {
            is_closed: true,
            ..Waiting::default()
        };
        drop(waiting);
        tracing::warn!("a window that does not read is let go");
        self.closes();
        self.lets_go.notify_one();
    }

    pub(crate) async fn lets_go(&self) {
        self.lets_go.notified().await;
    }

    pub(crate) fn output(&self, terminal: TerminalId, seq: u64, bytes: &[u8]) {
        let mut waiting = self.waiting();
        if waiting.behind.contains(&terminal) || waiting.is_closed || bytes.is_empty() {
            return;
        }
        let heavy = waiting.heavy.entry(terminal).or_default();
        *heavy += bytes.len();
        if *heavy > MOST_WAITING {
            waiting.drops_what_is_about(terminal);
            waiting.behind.insert(terminal);
        } else {
            waiting.adds(terminal, seq, bytes);
        }
        drop(waiting);
        self.news.notify_one();
    }

    pub(crate) fn wants(&self, terminal: TerminalId) {
        let mut waiting = self.waiting();
        if waiting.is_closed {
            return;
        }
        waiting.drops_what_is_about(terminal);
        waiting.behind.insert(terminal);
        drop(waiting);
        self.news.notify_one();
    }

    pub(crate) fn shows(&self, terminal: TerminalId, all: impl IntoIterator<Item = ToWindow>) {
        let mut waiting = self.waiting();
        waiting.drops_what_is_about(terminal);
        waiting.said.extend(all);
        drop(waiting);
        self.news.notify_one();
    }

    pub(crate) fn forgets(&self, terminal: TerminalId) {
        self.waiting().drops_what_is_about(terminal);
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
