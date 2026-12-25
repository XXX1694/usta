use std::fs::{File, TryLockError};
use std::io::{self, Read as _, Seek as _, Write as _};
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::{Duration, Instant};

use crate::files::{mark, mark_of, own_file};
use crate::place::Place;

const LOOKS_EVERY: Duration = Duration::from_millis(20);
pub(crate) const WAITS_FOR_ANOTHER: Duration = Duration::from_secs(10);

pub struct Lock {
    folder: File,
    file: File,
}

fn is_taken(of: &File, shared: bool) -> io::Result<bool> {
    let tried = match shared {
        true => of.try_lock_shared(),
        false => of.try_lock(),
    };
    match tried {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

fn signs(file: &mut File) -> io::Result<()> {
    file.set_len(0)?;
    file.rewind()?;
    writeln!(file, "{}", std::process::id())
}

pub fn claim(place: &Place) -> io::Result<Option<Lock>> {
    place.is_made()?;
    let folder = File::open(&place.folder)?;
    let mut file = own_file(&place.lock())?;
    if is_taken(&folder, false)? || is_taken(&file, false)? {
        return Ok(None);
    }
    let is_the_same = mark_of(&place.lock()) == Some(mark(&file.metadata()?));
    if !is_the_same || UnixStream::connect(&place.socket).is_ok() {
        return Ok(None);
    }
    signs(&mut file)?;
    Ok(Some(Lock { folder, file }))
}

impl Lock {
    pub(crate) fn stands_again(&mut self, place: &Place) -> io::Result<bool> {
        let is_there = mark_of(&place.lock()) == Some(mark(&self.file.metadata()?));
        let has_its_folder = mark_of(&place.folder) == Some(mark(&self.folder.metadata()?));
        if is_there && has_its_folder {
            return Ok(false);
        }
        place.is_made()?;
        let folder = File::open(&place.folder)?;
        let mut file = own_file(&place.lock())?;
        if (!has_its_folder && is_taken(&folder, false)?) || is_taken(&file, false)? {
            return Err(io::ErrorKind::ResourceBusy.into());
        }
        signs(&mut file)?;
        if !has_its_folder {
            self.folder = folder;
        }
        self.file = file;
        Ok(true)
    }
}

pub fn claim_or_find(place: &Place) -> io::Result<Option<Lock>> {
    let begun = Instant::now();
    while begun.elapsed() < WAITS_FOR_ANOTHER {
        if let Some(lock) = claim(place)? {
            return Ok(Some(lock));
        }
        if UnixStream::connect(&place.socket).is_ok() {
            return Ok(None);
        }
        thread::sleep(LOOKS_EVERY);
    }
    Err(io::ErrorKind::TimedOut.into())
}

pub(crate) fn is_held(place: &Place) -> io::Result<bool> {
    match File::open(&place.folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
        Ok(folder) => is_taken(&folder, true),
    }
}

pub fn holder(place: &Place) -> io::Result<Option<u32>> {
    if !is_held(place)? {
        return Ok(None);
    }
    let mut told = String::new();
    match File::open(place.lock()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?.read_to_string(&mut told)?,
    };
    Ok(told.trim().parse().ok())
}
