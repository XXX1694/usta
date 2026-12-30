use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{Flow, Piece, Program};

use super::line::{Book, Entry};
use crate::android::Sdk;
use crate::error::DeviceError;

const THREAD: &str = "usta-phone-log";
const QUICK: Duration = Duration::from_secs(10);
const LOOKS_EVERY: Duration = Duration::from_secs(2);
const GLANCE: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Waits,
    Follows,
    Lost,
}

#[derive(Default)]
struct Kept {
    book: Mutex<Book>,
    state: Mutex<State>,
    pages: Mutex<u64>,
    is_over: AtomicBool,
    last: Mutex<Option<Arc<str>>>,
}

struct Followed {
    process: String,
    flow: Option<Flow>,
    has_ended: Arc<AtomicBool>,
}

impl Followed {
    fn goes_on(&self) -> bool {
        self.flow.is_some() && !self.has_ended.load(Ordering::SeqCst)
    }
}

fn locked<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Kept {
    fn turns(&self) {
        *locked(&self.pages) += 1;
    }

    fn stands(&self, state: State) {
        if std::mem::replace(&mut *locked(&self.state), state) != state {
            self.turns();
        }
    }

    fn is_over(&self) -> bool {
        self.is_over.load(Ordering::SeqCst)
    }
}

pub struct Journal {
    kept: Arc<Kept>,
}

struct Follower {
    adb: Program,
    serial: String,
    app: String,
    kept: Arc<Kept>,
}

impl Journal {
    pub fn of_an_app(sdk: &Sdk, serial: &str, app: &str) -> Result<Self, DeviceError> {
        let kept = Arc::<Kept>::default();
        let follower = Follower {
            adb: sdk.adb().clone(),
            serial: serial.to_owned(),
            app: app.to_owned(),
            kept: Arc::clone(&kept),
        };
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || follower.runs())?;
        Ok(Self { kept })
    }

    pub fn pages(&self) -> u64 {
        *locked(&self.kept.pages)
    }

    pub fn state(&self) -> State {
        *locked(&self.kept.state)
    }

    pub fn entries(&self) -> Vec<Entry> {
        locked(&self.kept.book).entries()
    }

    pub fn clear(&self) {
        locked(&self.kept.book).clear();
        self.kept.turns();
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        self.kept.is_over.store(true, Ordering::SeqCst);
    }
}

impl Follower {
    fn asks(&self, words: &[&str]) -> Result<String, DeviceError> {
        let args: Vec<&str> = ["-s", &self.serial]
            .into_iter()
            .chain(words.iter().copied())
            .collect();
        Ok(self.adb.text(&args, QUICK)?)
    }

    fn process(&self) -> Result<Option<String>, DeviceError> {
        match self.asks(&["shell", "pidof", "-s", &self.app]) {
            Ok(said) => Ok(Some(said.trim().to_owned()).filter(|pid| is_a_number(pid))),
            Err(none) if none.failed_silently() => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn adds_the_crashes(&self) {
        let words = ["logcat", "-b", "crash", "-v", "time", "-d"];
        if let Ok(told) = self.asks(&words) {
            locked(&self.kept.book).adds_a_crash(&told, &self.app);
            self.kept.turns();
        }
    }

    fn follows(&self, process: String, goes_on: bool) -> Followed {
        let of = format!("--pid={process}");
        let since = locked(&self.kept.last).clone().filter(|_| goes_on);
        let mut words = vec!["-s", &self.serial, "logcat", "-v", "time", &of];
        if let Some(since) = &since {
            words.extend(["-T", since]);
        }
        let known = since.is_some().then(|| locked(&self.kept.book).entries());
        let mut known = known.unwrap_or_default();
        known.retain(|entry| Some(&entry.at) == since.as_ref());
        let has_ended = Arc::<AtomicBool>::default();
        let (kept, ends) = (Arc::clone(&self.kept), Arc::clone(&has_ended));
        let mut begun = Vec::new();
        let flow = self.adb.flows(&words, move |piece| {
            let bytes = match piece {
                Piece::Said(bytes) => bytes,
                Piece::Ended(_) => return ends.store(true, Ordering::SeqCst),
            };
            let mut book = locked(&kept.book);
            for part in bytes.split_inclusive(|byte| *byte == b'\n') {
                begun.extend_from_slice(part);
                if part.ends_with(b"\n") {
                    let at = book.logcat_after(&String::from_utf8_lossy(&begun), &mut known);
                    if at.is_some() {
                        *locked(&kept.last) = at;
                    }
                    begun.clear();
                }
            }
            drop(book);
            kept.turns();
        });
        let flow = flow.map_err(|error| tracing::warn!(%error, "a phone gave no log"));
        Followed {
            process,
            flow: flow.ok(),
            has_ended,
        }
    }

    fn rests(&self) {
        let until = Instant::now() + LOOKS_EVERY;
        while Instant::now() < until && !self.kept.is_over() {
            thread::sleep(GLANCE);
        }
    }

    fn runs(self) {
        let mut followed: Option<Followed> = None;
        let mut last = None;
        self.adds_the_crashes();
        while !self.kept.is_over() {
            match self.process() {
                Err(_) => {
                    followed = None;
                    self.kept.stands(State::Lost);
                }
                Ok(now) => {
                    let was = followed.as_ref().map(|followed| &followed.process);
                    let is_the_same = was == now.as_ref();
                    if !is_the_same && was.is_some() {
                        self.adds_the_crashes();
                    }
                    if !is_the_same || followed.as_ref().is_some_and(|it| !it.goes_on()) {
                        followed = now.map(|process| {
                            let goes_on = last.replace(process.clone()).as_ref() == Some(&process);
                            self.follows(process, goes_on)
                        });
                    }
                    self.kept.stands(match &followed {
                        Some(followed) if followed.goes_on() => State::Follows,
                        _ => State::Waits,
                    });
                }
            }
            self.rests();
        }
        drop(followed);
    }
}

fn is_a_number(pid: &str) -> bool {
    !pid.is_empty() && pid.bytes().all(|digit| digit.is_ascii_digit())
}
