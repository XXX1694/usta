use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read as _, Write as _};
use std::os::unix::process::ExitStatusExt as _;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::thread;

use alacritty_terminal::event::OnResize as _;
use alacritty_terminal::tty::{ChildEvent, EventedPty as _, EventedReadWrite as _, Pty};
use polling::{Event, Events, PollMode, Poller};

use crate::error::TerminalError;
use crate::grid_size::GridSize;
use crate::spawn::{SpawnOptions, open};
use crate::why::Why;

const AT_ONCE: usize = 64 * 1024;
const MOST_AT_ONCE: usize = 1024 * 1024;
const MOST_UNREAD: usize = 1024 * 1024;
const TOKEN: usize = 0;
const NAME: &str = "usta-terminal";

pub trait Hears: Send + 'static {
    fn output(&mut self, bytes: &[u8]);
    fn ended(&mut self, code: Option<i32>, signal: Option<i32>);
}

enum Order {
    Write(Vec<u8>),
    Resize(GridSize),
}

#[derive(Clone)]
pub struct Line {
    orders: Arc<Mutex<Sender<Order>>>,
    poller: Weak<Poller>,
    unread: Arc<AtomicUsize>,
    process: u32,
}

impl Line {
    pub fn process(&self) -> u32 {
        self.process
    }

    pub fn write(&self, bytes: impl Into<Vec<u8>>, why: Why) -> bool {
        let bytes = bytes.into();
        if why.begins_a_turn_for_usta() {
            tracing::info!(?why, bytes = bytes.len(), "Usta types into an agent");
        }
        let fits = |unread: usize| {
            let all = unread + bytes.len();
            (unread == 0 || all <= MOST_UNREAD).then_some(all)
        };
        let has_room = self.unread.try_update(SeqCst, SeqCst, fits).is_ok();
        !bytes.is_empty() && has_room && self.orders(Order::Write(bytes))
    }

    pub fn resize(&self, size: GridSize) -> bool {
        self.orders(Order::Resize(size))
    }

    fn orders(&self, order: Order) -> bool {
        let orders = self.orders.lock().unwrap_or_else(PoisonError::into_inner);
        let poller = self.poller.upgrade();
        orders.send(order).is_ok() && poller.is_some_and(|poller| poller.notify().is_ok())
    }
}

pub fn hold<H: Hears>(
    options: &SpawnOptions,
    hears: impl FnOnce(&Line) -> H,
) -> Result<Line, TerminalError> {
    let holder = std::process::id().to_string();
    let options = options.clone().with_env(ade_core::HELD_BY, holder);
    let pty = open(&options)?;
    let poller = Arc::new(Poller::new()?);
    let (tell, orders) = channel();
    let unread = Arc::<AtomicUsize>::default();
    let line = Line {
        orders: Arc::new(Mutex::new(tell)),
        poller: Arc::downgrade(&poller),
        unread: Arc::clone(&unread),
        process: pty.child().id(),
    };
    let holder = Holder {
        pty,
        poller,
        orders,
        hears: hears(&line),
        waiting: VecDeque::new(),
        unread,
        is_deaf: false,
    };
    thread::Builder::new()
        .name(NAME.to_owned())
        .spawn(move || holder.run())?;
    Ok(line)
}

struct Holder<H> {
    pty: Pty,
    poller: Arc<Poller>,
    orders: Receiver<Order>,
    hears: H,
    waiting: VecDeque<u8>,
    unread: Arc<AtomicUsize>,
    is_deaf: bool,
}

impl<H: Hears> Holder<H> {
    fn interest(&self) -> Event {
        let mut interest = Event::none(TOKEN);
        interest.readable = !self.is_deaf;
        interest.writable = !self.waiting.is_empty();
        interest
    }

    fn run(mut self) {
        let interest = self.interest();
        if let Err(error) = unsafe { self.pty.register(&self.poller, interest, PollMode::Level) } {
            tracing::error!(%error, "a terminal cannot be listened to");
            self.hears.ended(None, None);
            return;
        }
        let mut events = Events::new();
        let mut buffer = vec![0; AT_ONCE];
        let ended = loop {
            events.clear();
            match self.poller.wait(&mut events, None) {
                Err(error) if error.kind() != ErrorKind::Interrupted => break None,
                _ => {}
            }
            while let Ok(order) = self.orders.try_recv() {
                match order {
                    Order::Write(bytes) => self.waiting.extend(bytes),
                    Order::Resize(size) => self.pty.on_resize(size.window()),
                }
            }
            if let Some(ChildEvent::Exited(status)) = self.pty.next_child_event() {
                while self.reads(&mut buffer) > 0 {}
                break status;
            }
            self.reads(&mut buffer);
            if let Err(error) = self.writes() {
                tracing::warn!(%error, "a terminal does not take what was typed");
                self.unread.fetch_sub(self.waiting.len(), SeqCst);
                self.waiting = VecDeque::new();
            }
            let interest = self.interest();
            if self
                .pty
                .reregister(&self.poller, interest, PollMode::Level)
                .is_err()
            {
                break None;
            }
        };
        let _ = self.pty.deregister(&self.poller);
        let code = ended.and_then(|status| status.code());
        let signal = ended.and_then(|status| status.signal());
        self.hears.ended(code, signal);
    }

    fn reads(&mut self, buffer: &mut [u8]) -> usize {
        let mut all = 0;
        while all < MOST_AT_ONCE && !self.is_deaf {
            match self.pty.reader().read(buffer) {
                Ok(0) => self.is_deaf = true,
                Ok(count) => {
                    all += count;
                    self.hears.output(&buffer[..count]);
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                Err(_) => self.is_deaf = true,
            }
        }
        all
    }

    fn writes(&mut self) -> io::Result<()> {
        while !self.waiting.is_empty() {
            let (first, _) = self.waiting.as_slices();
            match self.pty.writer().write(first) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(count) => {
                    drop(self.waiting.drain(..count));
                    self.unread.fetch_sub(count, SeqCst);
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::Command;

    struct Tells(Sender<Vec<u8>>);

    impl Hears for Tells {
        fn output(&mut self, bytes: &[u8]) {
            let _ = self.0.send(bytes.to_vec());
        }

        fn ended(&mut self, _: Option<i32>, _: Option<i32>) {}
    }

    #[test]
    fn a_program_that_does_not_read_is_given_a_megabyte_and_the_rest_once_it_reads() {
        let script =
            "stty raw -echo; echo up; sleep 2; head -c 1000000 > /dev/null; echo read; cat";
        let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", script]));
        let (tell, told) = channel();
        let line = hold(&options, |_| Tells(tell)).unwrap();
        let mut seen = Vec::new();
        let mut until = |words: &str| {
            while !String::from_utf8_lossy(&seen).contains(words) {
                seen.extend(told.recv_timeout(Duration::from_secs(60)).unwrap());
            }
        };
        until("up");
        let taken = (0..64)
            .filter(|_| line.write(vec![b'x'; 64 * 1024], Why::Person))
            .count();
        assert!((15..=17).contains(&taken), "{taken} of 64 pieces");
        assert!(
            !line.write(vec![b'x'; MOST_UNREAD + 1], Why::Person),
            "not in one piece either"
        );
        until("read");
        let begun = Instant::now();
        while !line.write("word\n", Why::Person) {
            assert!(
                begun.elapsed() < Duration::from_secs(60),
                "there is room again"
            );
            thread::sleep(Duration::from_millis(20));
        }
        until("word");
    }
    #[test]
    fn a_paste_of_three_megabytes_arrives_whole() {
        let script = "stty raw -echo; echo up; head -c 3000000 | wc -c; echo counted";
        let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", script]));
        let (tell, told) = channel();
        let line = hold(&options, |_| Tells(tell)).unwrap();
        let mut seen = Vec::new();
        let mut until = |words: &str| {
            while !String::from_utf8_lossy(&seen).contains(words) {
                seen.extend(told.recv_timeout(Duration::from_secs(60)).unwrap());
            }
        };
        until("up");
        assert!(line.write(vec![b'p'; 3_000_000], Why::Person));
        assert!(
            !line.write(vec![b'p'; MOST_UNREAD], Why::Person),
            "one at a time"
        );
        until("3000000");
    }
}
