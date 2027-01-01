use std::fs::{self, File, TryLockError};
use std::io::{self, Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use crate::arrival::Arrival;

const PULSE: &str = "pulse";
const KNOCKS_EVERY: Duration = Duration::from_millis(50);
const KNOCKS: usize = 20;
const MOST_BETWEEN_TWO_LOOKS: Duration = Duration::from_secs(1);

#[derive(Clone, Debug)]
pub struct Pulse {
    beats: Sender<()>,
}

impl Pulse {
    pub fn of(new: &Arrival) -> Self {
        let file = new.room.join(PULSE);
        let (beats, heard) = channel();
        thread::spawn(move || is_written(&file, &heard));
        Self { beats }
    }

    pub fn beats(&self) {
        self.beats.send(()).ok();
    }
}

fn is_written(file: &Path, heard: &Receiver<()>) -> io::Result<()> {
    let mut kept = locked(file)?;
    kept.set_len(0)?;
    let own = std::process::id();
    let mut count = 0_u64;
    loop {
        kept.rewind()?;
        kept.write_all(format!("{own} {count}").as_bytes())?;
        if heard.recv().is_err() {
            return fs::remove_file(file);
        }
        count += 1;
    }
}

fn locked(file: &Path) -> io::Result<File> {
    let mut options = File::options();
    let kept = options
        .create(true)
        .truncate(false)
        .write(true)
        .open(file)?;
    let mut knocks = 0;
    loop {
        match kept.try_lock() {
            Ok(()) => return Ok(kept),
            Err(TryLockError::WouldBlock) if knocks < KNOCKS => thread::sleep(KNOCKS_EVERY),
            Err(TryLockError::WouldBlock) => return Err(io::ErrorKind::WouldBlock.into()),
            Err(TryLockError::Error(error)) => return Err(error),
        }
        knocks += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Life {
    Unknown,
    Goes,
    StandsStill(i32),
}

pub(crate) struct Watch {
    file: PathBuf,
    last: String,
    looked: Instant,
    still: Duration,
    hangs: Duration,
}

impl Watch {
    pub(crate) fn over(room: &Path, hangs: Duration) -> Self {
        Self {
            file: room.join(PULSE),
            last: String::new(),
            looked: Instant::now(),
            still: Duration::ZERO,
            hangs,
        }
    }

    pub(crate) fn looks(&mut self) -> Life {
        let since = std::mem::replace(&mut self.looked, Instant::now()).elapsed();
        let Some(said) = said_by_the_living(&self.file) else {
            self.still = Duration::ZERO;
            return Life::Unknown;
        };
        if said != self.last {
            self.last = said;
            self.still = Duration::ZERO;
            return Life::Goes;
        }
        self.still += since.min(MOST_BETWEEN_TWO_LOOKS);
        let pid = said.split(' ').next().and_then(|pid| pid.parse().ok());
        match pid.filter(|pid| *pid > 1 && self.still >= self.hangs) {
            Some(pid) => Life::StandsStill(pid),
            None => Life::Goes,
        }
    }

    pub(crate) fn is_over(&self) -> bool {
        said_by_the_living(&self.file).is_none()
    }
}

fn said_by_the_living(file: &Path) -> Option<String> {
    let mut file = File::open(file).ok()?;
    let Err(TryLockError::WouldBlock) = file.try_lock_shared() else {
        return None;
    };
    let mut said = String::new();
    file.read_to_string(&mut said).ok()?;
    Some(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONLY_A_HANG_TAKES: Duration = Duration::from_secs(60);

    fn comes(mut is_so: impl FnMut() -> bool) {
        let until = Instant::now() + ONLY_A_HANG_TAKES;
        while !is_so() {
            assert!(Instant::now() < until, "it did not come");
            thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn a_pulse_that_goes_is_life_and_one_that_stands_still_names_its_program() {
        let room = tempfile::tempdir().unwrap();
        let file = room.path().join(PULSE);
        fs::write(&file, "7 1234567890").unwrap();
        let mut watch = Watch::over(room.path(), Duration::from_millis(40));
        assert_eq!(watch.looks(), Life::Unknown, "nobody holds it");
        assert!(watch.is_over());

        let (beats, heard) = channel();
        let kept = file.clone();
        let own = thread::spawn(move || is_written(&kept, &heard));
        let first = format!("{} 0", std::process::id());
        comes(|| said_by_the_living(&file).as_ref() == Some(&first));
        assert_eq!(watch.looks(), Life::Goes);
        beats.send(()).unwrap();
        let second = format!("{} 1", std::process::id());
        comes(|| said_by_the_living(&file).as_ref() == Some(&second));
        thread::sleep(Duration::from_millis(60));
        assert_eq!(watch.looks(), Life::Goes, "it has beaten since");

        let pid = i32::try_from(std::process::id()).unwrap();
        comes(|| watch.looks() == Life::StandsStill(pid));
        assert!(!watch.is_over());

        drop(beats);
        own.join().unwrap().unwrap();
        assert_eq!(watch.looks(), Life::Unknown);
        assert!(watch.is_over());
    }

    #[test]
    fn a_watch_that_slept_itself_accuses_nobody() {
        let room = tempfile::tempdir().unwrap();
        let file = room.path().join(PULSE);
        let _kept = locked(&file).unwrap();
        fs::write(&file, "4242 0").unwrap();
        let mut watch = Watch::over(room.path(), Duration::from_secs(3));
        assert_eq!(watch.looks(), Life::Goes);
        let long_ago = Instant::now().checked_sub(Duration::from_secs(3_600));
        watch.looked = long_ago.unwrap_or(watch.looked);
        assert_eq!(watch.looks(), Life::Goes, "an hour counts as a second");
    }
}
