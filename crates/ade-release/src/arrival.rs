use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::bundle::Info;
use crate::fetch::forget;
use crate::hold::is_held;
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
            fs::write(self.room.join(ARRIVED), "").ok();
            fs::remove_file(self.room.join(REPLACED)).ok();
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
    room.join(ARRIVED).exists() || !room.join(REPLACED).exists()
}

pub(crate) fn goes_in_place(room: &Path, release: &Release) -> io::Result<()> {
    fs::create_dir_all(room)?;
    fs::write(room.join(REPLACED), release.tag())
}

pub(crate) fn is_taken_back(room: &Path) {
    fs::remove_file(room.join(REPLACED)).ok();
}

pub(crate) fn forget_the_last(room: &Path) {
    for left in [ARRIVED, REPLACED] {
        fs::remove_file(room.join(left)).ok();
    }
}
