use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::bundle::Info;
use crate::fault::Fault;
use crate::fetch::forget;
use crate::hold::is_held;
use crate::note::notes;
use crate::place::Place;
use crate::stage::clear;
use crate::version::Release;

const ARRIVED: &str = "arrived";
const REPLACED: &str = "replaced";
const LETS_GO: Duration = Duration::from_secs(10);
const LOOKS_EVERY: Duration = Duration::from_millis(100);

#[derive(Clone, Debug)]
pub struct Arrival {
    pub(crate) room: PathBuf,
    pub(crate) place: Place,
    release: Release,
}

impl Arrival {
    pub fn of(program: &Path, room: &Path) -> Option<Self> {
        let place = Place::of(program).ok()?;
        let release = Info::of(place.bundle()).ok()?.release;
        Some(Self {
            room: room.to_owned(),
            place,
            release,
        })
    }

    pub fn is_new(&self) -> bool {
        let named = fs::read_to_string(self.room.join(REPLACED));
        named.is_ok_and(|named| named == self.release.tag())
    }

    pub fn has_nobody_to_look_after_it(&self) -> bool {
        self.is_new() && self.place.beside().exists() && !is_held(self.place.bundle())
    }

    pub fn stays(&self) -> bool {
        let is_new = self.is_new();
        if is_new {
            let (arrived, mark) = (self.room.join(ARRIVED), self.room.join(REPLACED));
            if fs::write(&arrived, "").is_err() {
                fs::rename(&mark, &arrived).ok();
            }
            fs::remove_file(&mark).ok();
            forget(&self.room);
        }
        is_new
    }

    pub fn tidies(&self) -> bool {
        !self.room.join(REPLACED).exists() && clear(&self.place.beside())
    }

    pub fn tidies_soon(&self) {
        let until = Instant::now() + LETS_GO;
        while !self.tidies() && Instant::now() < until {
            thread::sleep(LOOKS_EVERY);
        }
    }
}

pub(crate) fn has_arrived(room: &Path) -> bool {
    room.join(ARRIVED).exists()
}

pub(crate) fn marked_as_new<T>(
    room: &Path,
    release: &Release,
    exchange: impl FnOnce() -> Result<T, Fault>,
) -> Result<T, Fault> {
    let marked = fs::create_dir_all(room).and_then(|()| notes(room, REPLACED, &release.tag()));
    if marked.is_err() {
        is_taken_back(room);
        let folder = room.to_owned();
        return Err(Fault::NoRights { folder });
    }
    let exchanged = exchange();
    if exchanged.is_err() {
        is_taken_back(room);
    }
    exchanged
}

pub(crate) fn is_taken_back(room: &Path) {
    fs::remove_file(room.join(REPLACED)).ok();
}

pub(crate) fn forget_the_last(room: &Path) {
    for left in [ARRIVED, REPLACED] {
        fs::remove_file(room.join(left)).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_does_not_outlive_an_exchange_that_failed() {
        let room = tempfile::tempdir().unwrap();
        let release = Release::tagged("v0.6.0-beta.31").unwrap();
        let mark = room.path().join(REPLACED);

        let failed = Fault::Tool { tool: "exchange" };
        let done = marked_as_new(room.path(), &release, || {
            assert!(mark.exists(), "the mark stands before the exchange");
            Err::<(), _>(failed.clone())
        });
        assert_eq!(done, Err(failed));
        assert!(!mark.exists());

        assert_eq!(marked_as_new(room.path(), &release, || Ok(7)), Ok(7));
        assert_eq!(fs::read_to_string(&mark).unwrap(), release.tag());
        assert!(!has_arrived(room.path()), "a mark is no arrival");
    }
}
