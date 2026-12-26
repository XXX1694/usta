use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{SessionId, TerminalId, time};
use ade_terminal::{Asks, Emulator, GridSize, Hears, Line, Palette, TerminalError, Why, hold};
use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::Notify;

use crate::launch::is_an_agent;
use crate::outbox::Outbox;
use crate::own_words::OwnWords;
use crate::processes::inhabited;
use crate::stop::end_one;
use crate::wire::{End, Seen, Shown, Size, Spawn, ToWindow};

mod phone;

const ENTER: &[u8] = b"\r";
const ESCAPE: &[u8] = b"\x1b";
const LONGEST_SNAPSHOT: usize = 32 * 1024 * 1024;
const LAST_WORDS: usize = 256 * 1024;
const MOST_ENDED: usize = 32;
const MOST_NOBODY_WAS_TOLD_OF: usize = 1_024;

struct Page {
    emulator: Emulator,
    seq: u64,
    title: Option<String>,
    ended: Option<End>,
    watchers: Vec<Arc<Outbox>>,
    is_at_rest: bool,
    was_told_of: bool,
    is_let_go: bool,
}

impl Page {
    fn rests(&mut self) {
        if self.ended.is_none() || !self.watchers.is_empty() || self.is_at_rest {
            return;
        }
        let last = self.emulator.replay_within(LAST_WORDS);
        let rows = last.iter().filter(|byte| **byte == b'\n').count();
        self.emulator = Emulator::with_scrollback(self.emulator.size(), rows);
        self.emulator.feed(last);
        self.is_at_rest = true;
    }
}

pub(crate) struct Seat {
    terminal: TerminalId,
    session: Option<SessionId>,
    about: Value,
    began: DateTime<Utc>,
    line: Line,
    page: Mutex<Page>,
    changes: Arc<Notify>,
}

fn held<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Seat {
    fn begin(spawn: &Spawn, changes: &Arc<Notify>) -> Result<Arc<Self>, TerminalError> {
        let options = spawn.options();
        let emulator = Emulator::with_scrollback(options.size, options.scrollback)
            .with_palette(options.palette);
        let (tell, told) = std::sync::mpsc::channel();
        hold(&options, |line| {
            let seat = Arc::new(Self {
                terminal: spawn.terminal,
                session: spawn.session,
                about: spawn.about.clone(),
                began: time::now(),
                line: line.clone(),
                page: Mutex::new(Page {
                    emulator,
                    seq: 0,
                    title: None,
                    ended: None,
                    watchers: Vec::new(),
                    is_at_rest: false,
                    was_told_of: false,
                    is_let_go: false,
                }),
                changes: Arc::clone(changes),
            });
            let _ = tell.send(Arc::clone(&seat));
            Ear(seat)
        })?;
        told.recv()
            .map_err(|_| TerminalError::Spawn(std::io::ErrorKind::BrokenPipe.into()))
    }

    fn page(&self) -> MutexGuard<'_, Page> {
        held(&self.page)
    }

    pub(crate) fn session(&self) -> Option<SessionId> {
        self.session
    }

    pub(crate) fn is_live(&self) -> bool {
        self.page().ended.is_none()
    }

    pub(crate) fn end(&self) -> Option<End> {
        self.page().ended
    }

    pub(crate) fn lets_go(&self) {
        self.page().is_let_go = true;
    }

    pub(crate) fn last_lines(&self, count: usize) -> String {
        let text = self.page().emulator.whole_text();
        let lines = text.lines().map(str::trim_end);
        let lines: Vec<&str> = lines.filter(|line| !line.trim().is_empty()).collect();
        lines[lines.len().saturating_sub(count)..].join("\n")
    }

    pub(crate) fn process(&self) -> u32 {
        self.line.process()
    }

    pub(crate) fn types_for_the_person(&self, bytes: Vec<u8>) -> bool {
        self.line.write(bytes, Why::Person)
    }

    pub(crate) fn hears(&self, words: &OwnWords) -> bool {
        let pasted = self.page().emulator.pasted(&words.typed());
        self.line.write(pasted, words.why())
    }

    pub(crate) fn takes_what_it_heard(&self, words: &OwnWords) {
        self.line.write(ENTER.to_vec(), words.why());
    }

    pub(crate) fn leaves_its_menu(&self) {
        self.line.write(ESCAPE.to_vec(), Why::Reset);
    }

    pub(crate) fn is_free_for_a_message(&self) -> bool {
        let page = self.page();
        page.ended.is_none() && page.emulator.is_free_for_a_message()
    }

    pub(crate) fn shows_a_menu(&self) -> bool {
        self.is_live() && !self.is_free_for_a_message()
    }

    pub(crate) fn resizes(&self, size: GridSize, who: &Arc<Outbox>) {
        let mut page = self.page();
        if page.emulator.size() == size {
            return;
        }
        page.emulator.resize(size);
        self.line.resize(size);
        for other in page.watchers.iter().filter(|it| !Arc::ptr_eq(it, who)) {
            other.wants(self.terminal);
        }
    }

    pub(crate) fn wears(&self, palette: Palette) {
        self.page().emulator.wears(palette);
    }

    fn seen(&self) -> Seen {
        let page = self.page();
        Seen {
            terminal: self.terminal,
            session: self.session,
            title: page.title.clone(),
            size: page.emulator.size().into(),
            ended: page.ended,
            about: self.about.clone(),
        }
    }

    pub(crate) fn is_watched_by(&self, who: &Arc<Outbox>) {
        let mut page = self.page();
        if !page.watchers.iter().any(|known| Arc::ptr_eq(known, who)) {
            page.watchers.push(Arc::clone(who));
        }
        who.wants(self.terminal);
    }

    pub(crate) fn shows(&self, to: &Arc<Outbox>) {
        let mut page = self.page();
        let ansi = page.emulator.replay_within(LONGEST_SNAPSHOT);
        let shown = Shown {
            terminal: self.terminal,
            seq: page.seq,
            title: page.title.clone(),
            size: Size::from(page.emulator.size()),
        };
        page.was_told_of |= page.ended.is_some();
        let end = page.ended.map(|end| ToWindow::Exited(self.terminal, end));
        let all = std::iter::once(ToWindow::Snapshot(shown, ansi)).chain(end);
        to.shows(self.terminal, all);
    }

    fn is_done_with(&self, who: &Arc<Outbox>) -> bool {
        let mut page = self.page();
        page.watchers.retain(|known| !Arc::ptr_eq(known, who));
        page.ended.is_some() && page.watchers.is_empty()
    }
}

struct Ear(Arc<Seat>);

impl Hears for Ear {
    fn output(&mut self, bytes: &[u8]) {
        let seat = &self.0;
        let mut page = seat.page();
        let passed = page.emulator.takes(bytes);
        for ask in page.emulator.asks() {
            match ask {
                Asks::Answer(answer) => {
                    seat.line.write(answer, Why::Answer);
                }
                Asks::Title(title) => page.title = title,
                Asks::Copy(_) | Asks::Bell => {}
            }
        }
        let seq = page.seq;
        page.seq += passed.len() as u64;
        for watcher in &page.watchers {
            watcher.output(seat.terminal, seq, &passed);
        }
    }

    fn ended(&mut self, code: Option<i32>, signal: Option<i32>) {
        let mut page = self.0.page();
        let end = End {
            code,
            signal,
            by_usta: page.is_let_go,
        };
        page.ended = Some(end);
        for watcher in &page.watchers {
            watcher.say(ToWindow::Exited(self.0.terminal, end));
        }
        page.was_told_of = !page.watchers.is_empty();
        page.rests();
        drop(page);
        self.0.changes.notify_waiters();
    }
}

#[derive(Default)]
pub(crate) struct Seats {
    all: Mutex<BTreeMap<TerminalId, Arc<Seat>>>,
    sessions: Mutex<BTreeSet<u32>>,
    has_a_queue: AtomicBool,
    pub(crate) changes: Arc<Notify>,
}

impl Seats {
    pub(crate) fn begins(&self, spawn: &Spawn, to: Option<&Arc<Outbox>>) -> Result<(), String> {
        let mut all = held(&self.all);
        if all.contains_key(&spawn.terminal) {
            return Err("this terminal is already open".to_owned());
        }
        let seat = Seat::begin(spawn, &self.changes).map_err(|error| error.to_string())?;
        all.insert(spawn.terminal, Arc::clone(&seat));
        drop(all);
        held(&self.sessions).insert(seat.process());
        self.forgets_the_oldest_ends();
        if let Some(to) = to {
            seat.is_watched_by(to);
        }
        self.changes.notify_waiters();
        Ok(())
    }

    fn forgets_the_oldest_ends(&self) {
        let mut all = held(&self.all);
        for (was_told_of, most) in [(true, MOST_ENDED), (false, MOST_NOBODY_WAS_TOLD_OF)] {
            let is_one = |seat: &&Arc<Seat>| {
                let page = seat.page();
                page.is_at_rest && page.was_told_of == was_told_of
            };
            let ended = all.values().filter(is_one);
            let ended: Vec<TerminalId> = ended.map(|seat| seat.terminal).collect();
            for terminal in ended.iter().take(ended.len().saturating_sub(most)) {
                all.remove(terminal);
            }
        }
    }

    pub(crate) fn seat(&self, terminal: TerminalId) -> Option<Arc<Seat>> {
        held(&self.all).get(&terminal).cloned()
    }

    pub(crate) fn everyone(&self) -> Vec<Arc<Seat>> {
        held(&self.all).values().cloned().collect()
    }

    pub(crate) fn live(&self) -> Vec<Arc<Seat>> {
        let mut all = self.everyone();
        all.retain(|seat| seat.is_live());
        all
    }

    pub(crate) fn sessions(&self) -> BTreeSet<u32> {
        held(&self.sessions).clone()
    }

    pub(crate) fn also_has(&self, session: u32) {
        held(&self.sessions).insert(session);
        self.changes.notify_waiters();
    }

    pub(crate) fn may_be_ended(&self, seat: &Seat) -> bool {
        self.forgets_the_gone();
        held(&self.sessions).contains(&seat.process())
    }

    pub(crate) fn ends(&self, terminal: TerminalId) {
        let seat = self.seat(terminal);
        if let Some(seat) = seat.filter(|seat| self.may_be_ended(seat)) {
            seat.lets_go();
            tokio::spawn(end_one(seat));
        }
    }

    pub(crate) fn is_anybody_left(&self) -> bool {
        self.has_a_queue.load(Ordering::Acquire) || !held(&self.sessions).is_empty()
    }

    pub(crate) fn leaves_somebody(&self) -> bool {
        self.forgets_the_gone();
        let live: BTreeSet<u32> = self.live().iter().map(|seat| seat.process()).collect();
        let sessions = held(&self.sessions);
        sessions.iter().any(|session| !live.contains(session))
    }

    pub(crate) fn serve_a_queue(&self, has_work: bool) {
        if self.has_a_queue.swap(has_work, Ordering::AcqRel) != has_work {
            self.changes.notify_waiters();
        }
    }

    pub(crate) fn forgets_the_gone(&self) {
        let mut sessions = held(&self.sessions);
        let live: BTreeSet<u32> = self.live().iter().map(|seat| seat.process()).collect();
        let ended: BTreeSet<u32> = sessions.difference(&live).copied().collect();
        if ended.is_empty() {
            return;
        }
        let still = inhabited(&ended);
        sessions.retain(|session| live.contains(session) || still.contains(session));
        drop(sessions);
        self.changes.notify_waiters();
    }

    pub(crate) fn seen(&self) -> Vec<Seen> {
        self.everyone().iter().map(|seat| seat.seen()).collect()
    }

    pub(crate) fn agents_of(&self, session: SessionId) -> Vec<TerminalId> {
        let live = self.live().into_iter();
        let own = live.filter(|it| it.session == Some(session) && is_an_agent(&it.about));
        own.map(|seat| seat.terminal).collect()
    }

    pub(crate) fn has_lost_its_agent(&self, session: SessionId) -> bool {
        let seen = self.seen().into_iter();
        let agents = seen.filter(|it| it.session == Some(session) && is_an_agent(&it.about));
        let ends: Vec<bool> = agents.map(|it| it.ended.is_some()).collect();
        !ends.is_empty() && !ends.contains(&false)
    }

    pub(crate) fn leaves(&self, terminal: TerminalId, who: &Arc<Outbox>) {
        who.forgets(terminal);
        if let Some(seat) = self.seat(terminal)
            && seat.is_done_with(who)
        {
            held(&self.all).remove(&terminal);
        }
    }

    pub(crate) fn is_left_by(&self, who: &Arc<Outbox>) {
        for seat in self.everyone() {
            if seat.is_done_with(who) {
                seat.page().rests();
            }
        }
        self.forgets_the_oldest_ends();
    }
}

#[cfg(test)]
mod tests;
