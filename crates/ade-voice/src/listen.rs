use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::fetch::{self, FetchFail, Going, Web};
use crate::follow::Follower;
use crate::hear::{HearFail, Hearing, Sound};
use crate::lang::Lang;
use crate::pack::Pack;
use crate::shelf::{SayFail, Shelf};

const LOOKS_EVERY: Duration = Duration::from_millis(40);
const LAST_WORD: Duration = Duration::from_millis(200);
const AT_ONCE: usize = tinyasr::SAMPLE_RATE as usize / 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub text: String,
    pub lang: Lang,
    pub is_known: bool,
    pub fetches: Option<(Lang, u8)>,
    pub over: Option<Result<(), Fail>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    Hear(HearFail),
    Say(SayFail),
}

#[derive(Default)]
struct Wire {
    told: Mutex<Told>,
    is_stopped: AtomicBool,
    is_left: AtomicBool,
    going: Mutex<Option<Arc<Going>>>,
}

impl Wire {
    fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn going(&self) -> MutexGuard<'_, Option<Arc<Going>>> {
        self.going.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_left(&self) -> bool {
        self.is_left.load(Ordering::Relaxed)
    }

    fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::Relaxed)
    }
}

pub struct Listening(Arc<Wire>);

impl Listening {
    pub(crate) fn begins(hearing: Hearing, home: &std::path::Path, web: Web, first: Lang) -> Self {
        let wire = Arc::new(Wire::default());
        wire.told().lang = first;
        let (of_the_worker, home) = (Arc::clone(&wire), home.to_owned());
        let worker = thread::Builder::new().name("usta-listens".into());
        let begun = worker.spawn(move || {
            let over = follows(&of_the_worker, hearing, Shelf::new(home), web, first);
            let mut told = of_the_worker.told();
            (told.fetches, told.over) = (None, Some(over));
        });
        if begun.is_err() {
            wire.told().over = Some(Err(Fail::Say(SayFail::Failed)));
        }
        Self(wire)
    }

    pub fn told(&self) -> Told {
        self.0.told().clone()
    }

    pub fn stops(&self) {
        self.0.is_stopped.store(true, Ordering::Relaxed);
    }

    pub fn does_without(&self) {
        if let Some(going) = self.0.going().as_ref() {
            going.cancel();
        }
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        self.0.is_left.store(true, Ordering::Relaxed);
        self.does_without();
    }
}

struct Fetch(thread::JoinHandle<Result<(), FetchFail>>);

impl Fetch {
    fn begins(wire: &Wire, web: &Web, home: &std::path::Path, pack: Pack) -> Option<Self> {
        let going = Arc::new(Going::default());
        *wire.going() = Some(Arc::clone(&going));
        let (web, home) = (web.clone(), home.to_owned());
        let worker = thread::Builder::new().name("usta-voice-pack".into());
        let begun = worker.spawn(move || fetch::bring(&web, &[pack], &home, &going));
        begun.ok().map(Self)
    }
}

fn follows(
    wire: &Wire,
    mut hearing: Hearing,
    shelf: Shelf,
    web: Web,
    first: Lang,
) -> Result<(), Fail> {
    let mut follower = Follower::new(&shelf, first).map_err(Fail::Say)?;
    let mut fetch: Option<Fetch> = None;
    let mut last_word: Option<Instant> = None;
    let mut is_heard_out = false;
    let mut lost = None;
    loop {
        if wire.is_left() {
            return Ok(());
        }
        if wire.is_stopped() && last_word.is_none() {
            last_word = Some(Instant::now());
        }
        let is_closing = last_word.is_some_and(|since| since.elapsed() >= LAST_WORD);
        if is_closing && !is_heard_out {
            hearing.closes();
        }
        if is_heard_out {
            thread::sleep(LOOKS_EVERY);
        } else {
            match hearing.waits(LOOKS_EVERY) {
                Ok(Sound::Came(sound)) => {
                    for sound in sound.chunks(AT_ONCE) {
                        follower.hears(sound);
                        shows(wire, &follower);
                    }
                }
                Ok(Sound::Quiet) => is_heard_out = is_closing,
                Ok(Sound::Over) => is_heard_out = true,
                Err(fail) => (is_heard_out, lost) = (true, Some(fail)),
            }
        }
        if fetch.as_ref().is_some_and(|fetch| fetch.0.is_finished()) {
            let came = fetch.take().and_then(|fetch| fetch.0.join().ok());
            match came {
                Some(Ok(())) => follower.has_come(),
                _ => follower.does_not_come(),
            }
        }
        if is_heard_out && fetch.is_none() && follower.is_over() {
            break;
        }
        if let Some(lang) = follower.lacks().filter(|_| fetch.is_none()) {
            fetch = Fetch::begins(wire, &web, shelf.home(), lang.pack());
            if fetch.is_none() {
                follower.does_not_come();
            }
        }
        shows(wire, &follower);
    }
    let (text, lang) = follower.ends();
    let mut told = wire.told();
    (told.text, told.lang, told.is_known) = (text, lang, true);
    lost.map_or(Ok(()), |fail| Err(Fail::Hear(fail)))
}

fn shows(wire: &Wire, follower: &Follower) {
    let percent = wire.going().as_ref().map_or(0, |going| going.percent());
    let mut told = wire.told();
    told.text = follower.text();
    told.lang = follower.lang();
    told.is_known = follower.is_known();
    told.fetches = follower.lacks().map(|lang| (lang, percent));
}
