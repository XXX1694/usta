mod book;
mod desk;
mod entry;
mod last_words;
mod panics;
mod tail;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use tracing::{Event, Level, Subscriber};
use tracing_subscriber::filter::{Filtered, LevelFilter, Targets};
use tracing_subscriber::layer::{Context, Layer};
use tracing_subscriber::registry::LookupSpan;

use crate::time;
use desk::{Desk, Order};
use entry::{Entry, said};

pub use book::{FILE, FILES, LONGEST};

const OWN: &str = "ade";
const TELL_AT_EVERY_START: [&str; 2] = ["gpui::text_system", "gpui_platform_apple::text_system"];
const AT_A_PANIC: Duration = Duration::from_millis(500);
const AT_THE_END: Duration = Duration::from_millis(100);

static JOURNAL: OnceLock<Journal> = OnceLock::new();

struct Journal {
    desk: Desk,
    folder: PathBuf,
}

impl Journal {
    fn waits_or_tells(&self, patience: Duration) {
        if !self.desk.wait(patience) {
            last_words::tell_what_waits();
        }
    }
}

pub fn begin(folder: &Path, first: &str) -> io::Result<()> {
    let desk = Desk::open(folder.to_owned())?;
    last_words::listen(desk.count())?;
    let folder = folder.to_owned();
    if JOURNAL.set(Journal { desk, folder }).is_err() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    tell(first);
    panics::watch(|told| {
        if let Some(journal) = JOURNAL.get() {
            journal.desk.wait(AT_A_PANIC);
            journal.desk.put(Order::told(told));
            journal.waits_or_tells(AT_A_PANIC);
        }
    });
    Ok(())
}

pub fn tell(words: &str) {
    if let Some(journal) = JOURNAL.get() {
        journal.desk.put(Order::told(said(time::now(), words)));
    }
}

pub fn end(words: &str) {
    if let Some(journal) = JOURNAL.get() {
        tell(words);
        journal.waits_or_tells(AT_THE_END);
    }
}

pub fn is_written() -> bool {
    JOURNAL
        .get()
        .is_none_or(|journal| journal.desk.count().is_even())
}

pub fn folder() -> Option<&'static Path> {
    JOURNAL.get().map(|journal| journal.folder.as_path())
}

pub struct Pen;

impl Pen {
    pub fn layer<S>() -> Filtered<Self, Targets, S>
    where
        S: Subscriber + for<'span> LookupSpan<'span>,
    {
        let heard = Targets::new()
            .with_targets(TELL_AT_EVERY_START.map(|target| (target, Level::ERROR)))
            .with_target(OWN, Level::INFO)
            .with_default(LevelFilter::WARN);
        Self.with_filter(heard)
    }
}

impl<S: Subscriber> Layer<S> for Pen {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        if let Some(journal) = JOURNAL.get() {
            let entry = Entry::of(event, time::now());
            journal.desk.put(Order::entry(entry));
        }
    }
}
