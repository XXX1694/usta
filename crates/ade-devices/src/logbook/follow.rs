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

    fn follows(&self, process: &str) -> Option<Flow> {
        let of = format!("--pid={process}");
        let words = ["-s", &self.serial, "logcat", "-v", "time", &of];
        let kept = Arc::clone(&self.kept);
        let mut begun = Vec::new();
        let flow = self.adb.flows(&words, move |piece| {
            if let Piece::Said(bytes) = piece {
                let mut book = locked(&kept.book);
                for part in bytes.split_inclusive(|byte| *byte == b'\n') {
                    begun.extend_from_slice(part);
                    if part.ends_with(b"\n") {
                        book.logcat(&String::from_utf8_lossy(&begun));
                        begun.clear();
                    }
                }
                drop(book);
                kept.turns();
            }
        });
        flow.map_err(|error| tracing::warn!(%error, "the log of a phone could not be read"))
            .ok()
    }

    fn rests(&self) {
        let until = Instant::now() + LOOKS_EVERY;
        while Instant::now() < until && !self.kept.is_over() {
            thread::sleep(GLANCE);
        }
    }

    fn runs(self) {
        let mut followed: Option<(String, Option<Flow>)> = None;
        self.adds_the_crashes();
        while !self.kept.is_over() {
            match self.process() {
                Err(_) => {
                    followed = None;
                    self.kept.stands(State::Lost);
                }
                Ok(now) => {
                    let was = followed.as_ref().map(|(process, _)| process.as_str());
                    if was != now.as_deref() {
                        if was.is_some() {
                            self.adds_the_crashes();
                        }
                        followed = now.map(|process| {
                            let flow = self.follows(&process);
                            (process, flow)
                        });
                    }
                    self.kept.stands(match followed {
                        Some(_) => State::Follows,
                        None => State::Waits,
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
