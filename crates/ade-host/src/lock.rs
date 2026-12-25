use std::fs::{self, File, TryLockError};
use std::io::{self, Read as _, Seek as _, Write as _};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use crate::caller::Peer;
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

fn is_answered(place: &Place) -> bool {
    let answers = UnixStream::connect(&place.socket).ok();
    let program = std::env::current_exe().ok();
    let peer = answers.as_ref().and_then(Peer::of);
    peer.is_some_and(|peer| peer.is_the_host(program.as_deref()))
}

pub fn claim(place: &Place) -> io::Result<Option<Lock>> {
    place.is_made()?;
    let folder = File::open(&place.folder)?;
    let mut file = own_file(&place.lock())?;
    if is_taken(&folder, false)? || is_taken(&file, false)? {
        return Ok(None);
    }
    let is_the_same = mark_of(&place.lock()) == Some(mark(&file.metadata()?));
    if !is_the_same || is_answered(place) {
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
        if !has_its_folder {
            place.is_made()?;
            let folder = File::open(&place.folder)?;
            if is_taken(&folder, false)? {
                return Err(io::ErrorKind::ResourceBusy.into());
            }
            self.folder = folder;
        }
        match fs::remove_file(place.lock()) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let mut file = own_file(&place.lock())?;
        if is_taken(&file, false)? {
            return Err(io::ErrorKind::ResourceBusy.into());
        }
        signs(&mut file)?;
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
        if is_answered(place) {
            return Ok(None);
        }
        thread::sleep(LOOKS_EVERY);
    }
    Err(io::ErrorKind::TimedOut.into())
}

pub struct Raises {
    _file: File,
}

pub fn raises(place: &Place) -> io::Result<Option<Raises>> {
    place.is_made()?;
    let mut file = own_file(&place.raiser())?;
    if is_taken(&file, false)? {
        return Ok(None);
    }
    signs(&mut file)?;
    Ok(Some(Raises { _file: file }))
}

fn written_in(file: PathBuf) -> io::Result<Option<u32>> {
    let mut told = String::new();
    match File::open(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?.read_to_string(&mut told)?,
    };
    Ok(told.trim().parse().ok())
}

pub(crate) fn raiser(place: &Place) -> io::Result<Option<u32>> {
    let is_there = match File::open(place.raiser()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => is_taken(&other?, true)?,
    };
    match is_there {
        true => written_in(place.raiser()),
        false => Ok(None),
    }
}

pub fn is_held(place: &Place) -> io::Result<bool> {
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
    written_in(place.lock())
}
