use std::fs::{File, TryLockError};
use std::io::{self, Read as _, Seek as _, Write as _};
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::{Duration, Instant};

use crate::place::Place;

const LOOKS_EVERY: Duration = Duration::from_millis(20);
const WAITS_FOR_ANOTHER: Duration = Duration::from_secs(10);

pub struct Lock {
    _file: File,
}

fn open(place: &Place) -> io::Result<File> {
    place.is_made()?;
    File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(place.lock())
}

pub fn claim(place: &Place) -> io::Result<Option<Lock>> {
    let mut file = open(place)?;
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(error)) => return Err(error),
    }
    file.set_len(0)?;
    file.rewind()?;
    writeln!(file, "{}", std::process::id())?;
    Ok(Some(Lock { _file: file }))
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

pub fn holder(place: &Place) -> io::Result<Option<u32>> {
    let mut file = match File::open(place.lock()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    match file.try_lock_shared() {
        Ok(()) => return Ok(None),
        Err(TryLockError::WouldBlock) => {}
        Err(TryLockError::Error(error)) => return Err(error),
    }
    let mut told = String::new();
    file.read_to_string(&mut told)?;
    Ok(told.trim().parse().ok())
}
