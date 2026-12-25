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

    pub fn write(&self, bytes: impl Into<Vec<u8>>) -> bool {
        let bytes = bytes.into();
        let fits = |unread: usize| {
            let all = unread + bytes.len();
            (all <= MOST_UNREAD).then_some(all)
        };
        let has_room = self.unread.fetch_update(SeqCst, SeqCst, fits).is_ok();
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
    let pty = open(options)?;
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
