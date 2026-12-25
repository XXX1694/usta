use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{SessionId, TerminalId};
use ade_terminal::{Asks, Emulator, GridSize, Hears, Line, Palette, TerminalError, hold};
use serde_json::Value;
use tokio::sync::Notify;

use crate::outbox::Outbox;
use crate::wire::{End, Seen, Shown, Size, Spawn, ToWindow};

const LONGEST_SNAPSHOT: usize = 32 * 1024 * 1024;
const LAST_WORDS: usize = 256 * 1024;
const MOST_ENDED: usize = 32;

struct Page {
    emulator: Emulator,
    seq: u64,
    title: Option<String>,
    ended: Option<End>,
    watchers: Vec<Arc<Outbox>>,
    is_at_rest: bool,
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
                line: line.clone(),
                page: Mutex::new(Page {
                    emulator,
                    seq: 0,
                    title: None,
                    ended: None,
                    watchers: Vec::new(),
                    is_at_rest: false,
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

    pub(crate) fn is_live(&self) -> bool {
        self.page().ended.is_none()
    }

    pub(crate) fn process(&self) -> u32 {
        self.line.process()
    }

    pub(crate) fn writes(&self, bytes: Vec<u8>) -> bool {
        self.line.write(bytes)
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
                    seat.line.write(answer);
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
        let end = End { code, signal };
        let mut page = self.0.page();
        page.ended = Some(end);
        for watcher in &page.watchers {
            watcher.say(ToWindow::Exited(self.0.terminal, end));
        }
        page.rests();
        drop(page);
        self.0.changes.notify_waiters();
    }
}

#[derive(Default)]
pub(crate) struct Seats {
    all: Mutex<BTreeMap<TerminalId, Arc<Seat>>>,
    pub(crate) changes: Arc<Notify>,
}

impl Seats {
    pub(crate) fn begins(&self, spawn: &Spawn, to: &Arc<Outbox>) -> Result<(), String> {
        let mut all = held(&self.all);
        if all.contains_key(&spawn.terminal) {
            return Err("this terminal is already open".to_owned());
        }
        let seat = Seat::begin(spawn, &self.changes).map_err(|error| error.to_string())?;
        all.insert(spawn.terminal, Arc::clone(&seat));
        drop(all);
        self.forgets_the_oldest_ends();
        seat.is_watched_by(to);
        self.changes.notify_waiters();
        Ok(())
    }

    fn forgets_the_oldest_ends(&self) {
        let mut all = held(&self.all);
        let ended = all.values().filter(|seat| seat.page().is_at_rest);
        let ended: Vec<TerminalId> = ended.map(|seat| seat.terminal).collect();
        for terminal in ended.iter().take(ended.len().saturating_sub(MOST_ENDED)) {
            all.remove(terminal);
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
        let all = held(&self.all);
        all.values().map(|seat| seat.process()).collect()
    }

    pub(crate) fn seen(&self) -> Vec<Seen> {
        self.everyone().iter().map(|seat| seat.seen()).collect()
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
