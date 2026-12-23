mod blocks;
mod fingers;
mod frameworks;
mod hid;
mod pacer;
mod proxy;
mod simulator;
mod turn;

use std::io::{self, Read, stdin, stdout};
use std::process;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use objc2::rc::autoreleasepool;

use self::fingers::{Body, Grasp};
use self::frameworks::Frameworks;
use self::hid::Hands;
use self::pacer::Pacer;
use self::simulator::{Change, Screen, Simulator, Watch};
use super::canvas::BGRA;
use super::clock::nanos;
use super::fault::Fault;
use super::port::Outbox;
use super::wire::{Asked, Told};
use crate::live::Pace;

const SHUT_DOWN: u64 = 1;
const BOOTED: u64 = 3;
const ASK_AGAIN: Duration = Duration::from_millis(100);
const LAST_MOMENT: Duration = Duration::from_secs(1);
const FAILED: i32 = 1;

type Held = Arc<Mutex<Option<Session>>>;

struct Session {
    screen: Screen,
    hands: Hands,
    watch: Option<Watch>,
}

struct Helper {
    frameworks: Frameworks,
    simulator: Arc<Simulator>,
    outbox: Outbox,
    held: Held,
    changes: Receiver<Change>,
    changed: Sender<Change>,
    pacer: Pacer,
    eager: Arc<AtomicBool>,
    pace: Pace,
    grasp: Grasp,
}

static FRAMES: AtomicU32 = AtomicU32::new(0);

pub(super) fn serve(udid: &str, port: &str) -> Result<(), String> {
    let served = Helper::open(udid, port).and_then(|helper| {
        let (grasp, mut body) = (helper.grasp.clone(), helper.body());
        let served = helper.run();
        grasp.lift(&mut body);
        thread::sleep(ASK_AGAIN);
        served
    });
    served.map_err(|fault| {
        let reason = fault.to_string();
        let last = if fault.is_for_good() {
            Told::Unfit(reason.clone())
        } else {
            Told::Broken(reason.clone())
        };
        let _ = tell(&last);
        reason
    })
}

fn tell(told: &Told) -> Result<(), Fault> {
    told.write(&mut stdout().lock())?;
    Ok(())
}

fn tell_a_frame() -> Result<(), Fault> {
    let number = FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
    tell(&Told::Frame {
        number,
        at: nanos(),
    })
}

fn locked(held: &Held) -> MutexGuard<'_, Option<Session>> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Helper {
    fn open(udid: &str, port: &str) -> Result<Self, Fault> {
        let frameworks = Frameworks::load()?;
        let simulator = Arc::new(Simulator::find(&frameworks, udid)?);
        let outbox = Outbox::find(port)?;
        let (changed, changes) = channel();
        let held = Held::default();
        let states = changed.clone();
        simulator.follow_state(move |change| {
            let _ = states.send(change);
        });
        let _ = changed.send(Change::State(simulator.state()));
        let mut pacer = Pacer::default();
        pacer.pace(Pace::Full);
        let helper = Self {
            frameworks,
            simulator,
            outbox,
            held,
            changes,
            changed,
            pacer,
            eager: Arc::new(AtomicBool::new(true)),
            pace: Pace::Full,
            grasp: Grasp::default(),
        };
        let (grasp, body) = (helper.grasp.clone(), helper.body());
        thread::Builder::new()
            .name("usta-asked".to_owned())
            .spawn(move || obey(&grasp, body))?;
        Ok(helper)
    }

    fn body(&self) -> Remote {
        Remote {
            held: Arc::clone(&self.held),
            simulator: Arc::clone(&self.simulator),
            changed: self.changed.clone(),
        }
    }

    fn run(mut self) -> Result<(), Fault> {
        loop {
            let now = Instant::now();
            let heard = match self.pacer.due() {
                Some(due) => self
                    .changes
                    .recv_timeout(due.saturating_duration_since(now)),
                None => self
                    .changes
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected),
            };
            match heard {
                Ok(change) => autoreleasepool(|_| self.changed(change))?,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
            if self.pacer.is_due(Instant::now()) {
                tell_a_frame()?;
            }
        }
    }

    fn changed(&mut self, change: Change) -> Result<(), Fault> {
        match change {
            Change::State(state) => self.state(state),
            Change::Surface => match locked(&self.held).as_ref() {
                Some(session) => self.hand_over(&session.screen),
                None => Ok(()),
            },
            Change::Gone => tell(&Told::Gone),
            Change::Turned(way) => tell(&Told::Turned(way)),
            Change::Frame if self.pacer.framed(Instant::now()) => tell_a_frame(),
            Change::Frame => Ok(()),
            Change::Pace(pace) => self.go_at(pace),
        }
    }

    fn state(&mut self, state: u64) -> Result<(), Fault> {
        tell(&Told::State(u32::try_from(state).unwrap_or(u32::MAX)))?;
        if state == SHUT_DOWN {
            *locked(&self.held) = None;
        }
        if state != BOOTED || locked(&self.held).is_some() {
            return Ok(());
        }
        match self.session() {
            Ok(session) => {
                let mut held = locked(&self.held);
                let session = held.insert(session);
                tell(&Told::Turned(session.screen.orientation()))?;
                self.hand_over(&session.screen)
            }
            Err(Fault::NotReady(_)) => {
                let again = self.changed.clone();
                let simulator = Arc::clone(&self.simulator);
                thread::spawn(move || {
                    thread::sleep(ASK_AGAIN);
                    let _ = again.send(Change::State(simulator.state()));
                });
                Ok(())
            }
            Err(other) => Err(other),
        }
    }

    fn session(&self) -> Result<Session, Fault> {
        let screen = self.simulator.screen()?;
        let surface = screen
            .surface()
            .ok_or_else(|| Fault::NotReady("the screen has no picture yet".to_owned()))?;
        if surface.pixel_format() != BGRA {
            return Err(Fault::Changed {
                what: "the picture's format",
                expected: format!("{BGRA:#x}"),
                found: format!("{:#x}", surface.pixel_format()),
            });
        }
        let hands = Hands::over(&self.frameworks, &self.simulator)?;
        let watch = (self.pace != Pace::Paused).then(|| self.watch(&screen));
        Ok(Session {
            screen,
            hands,
            watch,
        })
    }

    fn watch(&self, screen: &Screen) -> Watch {
        let (changed, eager) = (self.changed.clone(), Arc::clone(&self.eager));
        self.simulator.watch(screen, move |change| {
            if change == Change::Frame && eager.load(Ordering::Relaxed) {
                let _ = tell_a_frame();
            } else {
                let _ = changed.send(change);
            }
        })
    }

    fn go_at(&mut self, pace: Pace) -> Result<(), Fault> {
        self.pace = pace;
        self.pacer.pace(pace);
        self.eager.store(pace == Pace::Full, Ordering::Relaxed);
        let mut held = locked(&self.held);
        let Some(session) = held.as_mut() else {
            return Ok(());
        };
        if pace == Pace::Paused {
            session.watch = None;
            return Ok(());
        }
        if session.watch.is_none() {
            session.watch = Some(self.watch(&session.screen));
            tell(&Told::Turned(session.screen.orientation()))?;
            self.hand_over(&session.screen)?;
        }
        Ok(())
    }

    fn hand_over(&self, screen: &Screen) -> Result<(), Fault> {
        let Some(surface) = screen.surface() else {
            return Ok(());
        };
        self.outbox.send(&surface)?;
        tell(&Told::Surface)
    }
}

struct Remote {
    held: Held,
    simulator: Arc<Simulator>,
    changed: Sender<Change>,
}

impl Body for Remote {
    fn act(&mut self, asked: Asked) -> Result<(), Fault> {
        if let Asked::Pace(pace) = asked {
            let _ = self.changed.send(Change::Pace(pace));
            return Ok(());
        }
        autoreleasepool(|_| {
            let held = locked(&self.held);
            let Some(session) = held.as_ref() else {
                return Err(Fault::NotReady("there is no screen to act on".to_owned()));
            };
            match asked {
                Asked::Touch(touch) => session.hands.touch(touch),
                Asked::Key { usage, down } => {
                    session.hands.key(usage, down);
                    Ok(())
                }
                Asked::Button(button) => {
                    session.hands.press(button);
                    Ok(())
                }
                Asked::Turn(way) => turn::to(&self.simulator, way),
                Asked::Pace(_) => Ok(()),
            }
        })
    }
}

fn obey(grasp: &Grasp, mut body: Remote) {
    let asked = Ending {
        from: stdin().lock(),
        bell: Some(last_moment()),
    };
    grasp.listen(asked, &mut body);
    thread::sleep(ASK_AGAIN);
    process::exit(0);
}

struct Ending<R> {
    from: R,
    bell: Option<Sender<()>>,
}

impl<R: Read> Read for Ending<R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let read = self.from.read(into);
        if matches!(read, Ok(0) | Err(_)) {
            self.bell = None;
        }
        read
    }
}

fn last_moment() -> Sender<()> {
    let (bell, ends) = channel::<()>();
    thread::spawn(move || {
        let _ = ends.recv();
        thread::sleep(LAST_MOMENT);
        unsafe { libc::_exit(FAILED) };
    });
    bell
}
