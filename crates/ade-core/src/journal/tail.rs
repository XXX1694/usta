use std::ffi::c_int;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};

pub(super) const LINES: usize = 64;
const LONGEST: usize = 1_024;
const PENDING: u64 = 1;
const BUSY: u64 = 2;
const DONE: u64 = 3;
const STATES: u64 = 4;
const MISSING: &[u8] = b" lines before these were not written in time\n";
const DIGITS: usize = 20;

struct Slot {
    state: AtomicU64,
    is_cut: AtomicBool,
    length: AtomicUsize,
    words: [AtomicU8; LONGEST],
}

pub(super) struct Tail {
    next: AtomicU64,
    is_closed: AtomicBool,
    slots: [Slot; LINES],
}

pub(super) static TAIL: Tail = Tail::empty();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ticket(u64);

impl Ticket {
    fn is(self, state: u64) -> u64 {
        self.0 * STATES + state
    }
}

impl Slot {
    const fn empty() -> Self {
        Self {
            state: AtomicU64::new(DONE),
            is_cut: AtomicBool::new(false),
            length: AtomicUsize::new(0),
            words: [const { AtomicU8::new(0) }; LONGEST],
        }
    }

    fn pending(&self) -> Option<Ticket> {
        let state = self.state.load(Ordering::SeqCst);
        (state % STATES == PENDING).then_some(Ticket(state / STATES))
    }

    fn is_done(&self, ticket: Ticket) {
        let (pending, done) = (ticket.is(PENDING), ticket.is(DONE));
        let _ = self
            .state
            .compare_exchange(pending, done, Ordering::SeqCst, Ordering::SeqCst);
    }
}

impl Tail {
    pub(super) const fn empty() -> Self {
        Self {
            next: AtomicU64::new(1),
            is_closed: AtomicBool::new(false),
            slots: [const { Slot::empty() }; LINES],
        }
    }

    fn slot(&self, ticket: Ticket) -> Option<&Slot> {
        let place = usize::try_from(ticket.0).ok()? % LINES;
        self.slots.get(place)
    }

    pub(super) fn keep(&self, line: &str) -> Ticket {
        let ticket = Ticket(self.next.fetch_add(1, Ordering::SeqCst));
        if let Some(slot) = self.slot(ticket) {
            slot.state.store(ticket.is(BUSY), Ordering::SeqCst);
            let line = line.trim_end_matches('\n');
            let body = line.bytes().take(LONGEST - 1);
            let mut length = 0;
            for (place, byte) in slot.words.iter().zip(body.chain(*b"\n")) {
                place.store(byte, Ordering::Relaxed);
                length += 1;
            }
            slot.length.store(length, Ordering::Relaxed);
            slot.is_cut.store(line.len() >= LONGEST, Ordering::Relaxed);
            slot.state.store(ticket.is(PENDING), Ordering::SeqCst);
        }
        ticket
    }

    pub(super) fn is_written(&self, ticket: Ticket) {
        if let Some(slot) = self.slot(ticket) {
            slot.is_done(ticket);
        }
    }

    pub(super) fn close(&self) {
        self.is_closed.store(true, Ordering::SeqCst);
    }

    pub(super) fn is_closed(&self) -> bool {
        self.is_closed.load(Ordering::SeqCst)
    }

    pub(super) fn was_told(&self, ticket: Ticket) -> bool {
        let told = ticket.is(DONE);
        let slot = self.slot(ticket);
        self.is_closed() || slot.is_some_and(|slot| slot.state.load(Ordering::SeqCst) == told)
    }

    pub(super) fn tell(&self, place: c_int, waiting: u64) {
        let end = self.next.load(Ordering::SeqCst);
        let here = self.slots.iter().filter(|slot| slot.pending().is_some());
        let here = here.fold(0, |count, _| count + 1);
        if waiting > here {
            tell_of_the_missing(place, waiting - here);
        }
        let mut last = 0;
        while let Some((ticket, slot)) = self.oldest_between(last, end) {
            let mut words = [0; LONGEST];
            let length = slot.length.load(Ordering::Relaxed).min(LONGEST);
            for (word, kept) in words.iter_mut().zip(&slot.words) {
                *word = kept.load(Ordering::Relaxed);
            }
            put(place, words.get(..length).unwrap_or_default());
            if !slot.is_cut.load(Ordering::Relaxed) {
                slot.is_done(ticket);
            }
            last = ticket.0;
        }
    }

    fn oldest_between(&self, last: u64, end: u64) -> Option<(Ticket, &Slot)> {
        let mut oldest: Option<(Ticket, &Slot)> = None;
        for slot in &self.slots {
            if let Some(ticket) = slot.pending()
                && (last + 1..end).contains(&ticket.0)
                && oldest.is_none_or(|(known, _)| ticket.0 < known.0)
            {
                oldest = Some((ticket, slot));
            }
        }
        oldest
    }
}

fn tell_of_the_missing(place: c_int, mut missing: u64) {
    let mut digits = [b'0'; DIGITS];
    let mut first = DIGITS;
    for (at, digit) in digits.iter_mut().enumerate().rev() {
        *digit = b'0' + u8::try_from(missing % 10).unwrap_or_default();
        missing /= 10;
        first = at;
        if missing == 0 {
            break;
        }
    }
    put(place, digits.get(first..).unwrap_or_default());
    put(place, MISSING);
}

pub(super) fn put(place: c_int, mut words: &[u8]) {
    while !words.is_empty() {
        let written = unsafe { libc::write(place, words.as_ptr().cast(), words.len()) };
        match usize::try_from(written) {
            Ok(written) if written > 0 => words = words.get(written..).unwrap_or_default(),
            _ => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::os::fd::AsRawFd as _;
    use std::thread;

    use super::*;

    fn told(tail: &Tail, waiting: u64) -> Vec<String> {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("told");
        tail.tell(File::create(&file).unwrap().as_raw_fd(), waiting);
        let told = fs::read_to_string(&file).unwrap();
        told.lines().map(str::to_owned).collect()
    }

    #[test]
    fn what_nobody_has_written_is_told_in_its_order_and_once() {
        let tail = Tail::empty();
        let tickets: Vec<Ticket> = (0..10)
            .map(|it| tail.keep(&format!("line {it}\n")))
            .collect();
        for ticket in &tickets[..7] {
            tail.is_written(*ticket);
        }
        assert_eq!(told(&tail, 3), ["line 7", "line 8", "line 9"]);
        assert!(told(&tail, 0).is_empty());
        assert!(tail.was_told(tickets[9]));
        tail.keep("line 10");
        assert_eq!(told(&tail, 1), ["line 10"]);
    }

    #[test]
    fn of_many_the_last_are_told_and_the_others_counted() {
        let tail = Tail::empty();
        let tickets: Vec<Ticket> = (0..3_000)
            .map(|it| tail.keep(&format!("line {it}\n")))
            .collect();
        let told = told(&tail, 3_000);
        assert_eq!(told.len(), LINES + 1);
        assert_eq!(told[0], "2936 lines before these were not written in time");
        assert_eq!(
            (told[1].as_str(), told[64].as_str()),
            ("line 2936", "line 2999")
        );
        assert!(!tail.was_told(tickets[0]), "the writer still has it");
        assert!(tail.was_told(tickets[2_999]));
    }

    #[test]
    fn a_long_line_is_cut_and_still_ends() {
        let tail = Tail::empty();
        tail.keep(&format!("{}\n", "x".repeat(9_000)));
        tail.keep("short");
        let told = told(&tail, 2);
        assert_eq!((told[0].len(), told[1].as_str()), (LONGEST - 1, "short"));
    }

    #[test]
    fn who_goes_on_writing_does_not_keep_the_telling_going() {
        let tail = Tail::empty();
        for number in 0..LINES {
            tail.keep(&format!("before {number}\n"));
        }
        let told = thread::scope(|scope| {
            let tail = &tail;
            for _ in 0..4 {
                scope.spawn(move || {
                    for _ in 0..200_000 {
                        tail.keep("after\n");
                    }
                });
            }
            told(tail, 0)
        });
        assert!(told.len() <= LINES, "{} lines", told.len());
    }

    #[test]
    fn a_line_that_was_cut_is_left_to_the_writer() {
        let tail = Tail::empty();
        let long = tail.keep(&"x".repeat(9_000));
        let short = tail.keep("short");
        assert_eq!(told(&tail, 2).len(), 2);
        assert!(tail.was_told(short));
        assert!(!tail.was_told(long), "the whole of it is still to come");
    }

    #[test]
    fn many_who_write_at_once_lose_nothing_but_the_oldest() {
        let tail = Tail::empty();
        thread::scope(|scope| {
            for writer in 0..8 {
                let tail = &tail;
                scope.spawn(move || {
                    for line in 0..500 {
                        tail.keep(&format!("{writer} says {line:03}\n"));
                    }
                });
            }
        });
        let told = told(&tail, 4_000);
        assert_eq!(told.len(), LINES + 1);
        assert!(
            told[1..]
                .iter()
                .all(|line| line.len() == "0 says 000".len())
        );
    }
}
