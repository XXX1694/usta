use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use super::book::{Book, LONGEST};
use super::entry::{Entry, said};
use super::tail::{TAIL, Ticket};
use crate::time;

const WAITING: usize = 4_096;
const REPEATS_ARE_TOLD_AFTER: Duration = Duration::from_secs(10);
const LOOKS_AGAIN: Duration = Duration::from_millis(1);

pub(super) struct Order {
    ticket: Option<Ticket>,
    line: String,
    entry: Option<Entry>,
}

impl Order {
    pub(super) fn entry(entry: Entry) -> Self {
        let told = Self::told(entry.line());
        Self {
            entry: Some(entry),
            ..told
        }
    }

    pub(super) fn told(line: String) -> Self {
        Self {
            ticket: Some(TAIL.keep(&line)),
            line,
            entry: None,
        }
    }

    fn of_the_missing(lines: u64) -> Self {
        let words = format!("{lines} lines before this one came too fast and are left out");
        Self {
            ticket: None,
            line: said(time::now(), &words),
            entry: None,
        }
    }
}

#[derive(Default)]
pub(super) struct Count {
    taken: AtomicU64,
    written: AtomicU64,
}

impl Count {
    pub(super) fn waiting(&self) -> u64 {
        let written = self.written.load(Ordering::SeqCst);
        self.taken.load(Ordering::SeqCst).saturating_sub(written)
    }

    pub(super) fn is_even(&self) -> bool {
        self.waiting() == 0
    }
}

pub(super) struct Desk {
    orders: SyncSender<Order>,
    count: Arc<Count>,
    left_out: AtomicU64,
    writer: ThreadId,
}

impl Desk {
    pub(super) fn open(folder: PathBuf) -> io::Result<Self> {
        let (orders, received) = sync_channel(WAITING);
        let count = Arc::new(Count::default());
        let counted = Arc::clone(&count);
        let writer = thread::Builder::new()
            .name("usta-journal".to_owned())
            .spawn(move || Writer::new(&folder, counted).write(&received))?;
        Ok(Self {
            orders,
            count,
            left_out: AtomicU64::new(0),
            writer: writer.thread().id(),
        })
    }

    pub(super) fn count(&self) -> Arc<Count> {
        Arc::clone(&self.count)
    }

    pub(super) fn put(&self, order: Order) {
        if self.left_out.load(Ordering::Relaxed) > 0 {
            let missing = self.left_out.swap(0, Ordering::Relaxed);
            if !self.hand_over(Order::of_the_missing(missing)) {
                self.left_out.fetch_add(missing, Ordering::Relaxed);
            }
        }
        if !self.hand_over(order) {
            self.left_out.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn hand_over(&self, order: Order) -> bool {
        self.count.taken.fetch_add(1, Ordering::SeqCst);
        match self.orders.try_send(order) {
            Ok(()) => true,
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => {
                self.count.taken.fetch_sub(1, Ordering::SeqCst);
                false
            }
        }
    }

    pub(super) fn wait(&self, patience: Duration) -> bool {
        if thread::current().id() == self.writer {
            return false;
        }
        let until = Instant::now() + patience;
        while !self.count.is_even() {
            if Instant::now() >= until {
                return false;
            }
            thread::sleep(LOOKS_AGAIN);
        }
        true
    }
}

struct Writer {
    book: Book,
    count: Arc<Count>,
    last: Option<Entry>,
    repeated: u64,
    unwritten: u64,
}

impl Writer {
    fn new(folder: &Path, count: Arc<Count>) -> Self {
        Self {
            book: Book::new(folder, LONGEST),
            count,
            last: None,
            repeated: 0,
            unwritten: 0,
        }
    }

    fn write(mut self, orders: &Receiver<Order>) {
        loop {
            let patience = match self.repeated {
                0 => Duration::MAX,
                _ => REPEATS_ARE_TOLD_AFTER,
            };
            match orders.recv_timeout(patience) {
                Ok(order) => {
                    self.take(order);
                    self.count.written.fetch_add(1, Ordering::SeqCst);
                }
                Err(RecvTimeoutError::Timeout) => self.tell_of_repeats(),
                Err(RecvTimeoutError::Disconnected) => return self.tell_of_repeats(),
            }
        }
    }

    fn take(&mut self, order: Order) {
        let Order {
            ticket,
            line,
            entry,
        } = order;
        if ticket.map_or(TAIL.is_closed(), |ticket| TAIL.was_told(ticket)) {
            return;
        }
        let pair = self.last.as_ref().zip(entry.as_ref());
        if pair.is_some_and(|(last, entry)| last.is_the_same_as(entry)) {
            self.repeated += 1;
        } else {
            self.tell_of_repeats();
            self.put_down(&line);
            self.last = entry;
        }
        if let Some(ticket) = ticket {
            TAIL.is_written(ticket);
        }
    }

    fn tell_of_repeats(&mut self) {
        let repeated = std::mem::take(&mut self.repeated);
        if repeated > 0 {
            let words = format!("the line before came {repeated} times more");
            self.put_down(&said(time::now(), &words));
        }
    }

    fn put_down(&mut self, line: &str) {
        let missing = match self.unwritten {
            0 => String::new(),
            lost => said(
                time::now(),
                &format!("{lost} lines before this one could not be written"),
            ),
        };
        match self.book.write(&format!("{missing}{line}")) {
            Ok(()) => self.unwritten = 0,
            Err(_) => self.unwritten += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};

    use super::super::book::FILE;
    use super::*;

    #[derive(Clone)]
    struct Heard(SyncSender<Entry>);

    impl<S: tracing::Subscriber> Layer<S> for Heard {
        fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
            self.0.send(Entry::of(event, time::now())).unwrap();
        }
    }

    fn entry(number: u32) -> Entry {
        let (heard, entries) = sync_channel(1);
        let subscriber = tracing_subscriber::registry().with(Heard(heard));
        tracing::subscriber::with_default(subscriber, || {
            tracing::warn!(number, "a picture was not painted");
        });
        entries.recv().unwrap()
    }

    #[test]
    fn who_writes_a_line_never_waits_for_the_disk() {
        let (orders, never_read) = sync_channel(WAITING);
        let desk = Desk {
            orders,
            count: Arc::default(),
            left_out: AtomicU64::new(0),
            writer: thread::current().id(),
        };
        for number in 0..10_000 {
            desk.put(Order::told(format!("{number}\n")));
        }
        assert_eq!(never_read.try_iter().take(WAITING).count(), WAITING);
        desk.put(Order::told("after\n".to_owned()));
        let told: Vec<String> = never_read.try_iter().map(|order| order.line).collect();
        assert_eq!(told.len(), 2);
        assert!(told[0].ends_with("5904 lines before this one came too fast and are left out\n"));
        assert_eq!(told[1], "after\n");
    }

    #[test]
    fn a_line_that_comes_again_and_again_is_counted() {
        let folder = tempfile::tempdir().unwrap();
        let mut writer = Writer::new(folder.path(), Arc::default());
        for number in [1, 1, 1, 1, 2] {
            writer.take(Order::entry(entry(number)));
        }
        let told = fs::read_to_string(folder.path().join(FILE)).unwrap();
        let lines: Vec<&str> = told.lines().collect();
        assert_eq!(lines.len(), 3, "{told}");
        assert!(lines[0].ends_with("a picture was not painted number=1"));
        assert!(lines[1].ends_with("the line before came 3 times more"));
        assert!(lines[2].ends_with("number=2"));
    }
}
