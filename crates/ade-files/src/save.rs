use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::error::FileError;
use crate::form::Form;
use crate::kept::{Kept, Subject};
use crate::open::{Access, Found, Raw, Why, access, is_missing, open, read};
use crate::stamp::{Seen, Stamp, Sum, sum};

mod exchange;
mod in_place;
mod system;
mod turn;

pub(crate) use exchange::{fresh_name, is_a_fresh_name, remove};
pub(crate) use in_place::overwrite;
pub(crate) use system::forget_rules;

const QUIET: Duration = Duration::from_millis(15);
const LONGEST_WAIT: u32 = 12;

pub struct Save<'a> {
    pub path: &'a Path,
    pub text: &'a str,
    pub form: &'a Form,
    pub over: &'a Stamp,
    pub in_place: bool,
}

pub struct Create<'a> {
    pub path: &'a Path,
    pub text: &'a str,
    pub form: &'a Form,
    pub like: Option<&'a Stamp>,
}

#[derive(Debug, thiserror::Error)]
pub enum Refused {
    #[error("the file was changed by somebody else")]
    Changed(Box<Found>),
    #[error("the file is not there any more")]
    Gone,
    #[error("the file can only be read")]
    OnlyRead(Why),
    #[error("there is no space left on the disk")]
    NoSpace,
    #[error("the file cannot be written: {0}")]
    Failed(#[source] io::Error),
}

struct Job<'a> {
    target: &'a Path,
    subject: Subject<'a>,
    before: &'a Raw,
    bytes: &'a [u8],
    sum: Sum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Staged {
    Apart,
    Beside,
}

enum Way {
    Done(Stamp),
    Blocked,
}

pub fn save(ask: &Save<'_>, kept: &Kept) -> Result<Stamp, Refused> {
    let target = fs::canonicalize(ask.path)?;
    let turn = turn::of(&target);
    let _turn = turn.wait();
    let before = read(&target)?;
    if !before.stamp.same_text(ask.over) {
        return Err(changed(ask.path));
    }
    let bytes = ask
        .form
        .written(ask.text, &before.bytes)
        .map_err(|name| Refused::OnlyRead(Why::NotUtf8(name)))?;
    if bytes == before.bytes {
        return Ok(before.stamp);
    }
    if let Access::OnlyRead(why) = access(&target, &before.known) {
        return Err(Refused::OnlyRead(why));
    }
    let job = Job {
        target: &target,
        subject: kept.subject(ask.path, &target),
        before: &before,
        sum: sum(&bytes),
        bytes: &bytes,
    };
    match written(&job, ask.in_place, kept) {
        Err(Refused::Changed(_)) => Err(changed(ask.path)),
        written => written,
    }
}

fn written(job: &Job<'_>, in_place: bool, kept: &Kept) -> Result<Stamp, Refused> {
    if !in_place && exchange::is_possible(job) {
        for staged in [Staged::Apart, Staged::Beside] {
            if let Way::Done(stamp) = exchange::write(job, staged, kept)? {
                return Ok(stamp);
            }
        }
    }
    in_place::write(job, kept)
}

pub fn create(ask: &Create<'_>, kept: &Kept) -> Result<Stamp, Refused> {
    let target = end_of_links(ask.path)?;
    let turn = turn::of(&target);
    let _turn = turn.wait();
    let bytes = ask
        .form
        .written(ask.text, &[])
        .map_err(|name| Refused::OnlyRead(Why::NotUtf8(name)))?;
    let folder = target
        .parent()
        .ok_or_else(|| io::Error::from(ErrorKind::InvalidInput))?;
    fs::create_dir_all(folder)?;
    let subject = kept.subject(ask.path, &target);
    let mode = ask.like.map(Stamp::mode);
    match exchange::create(&target, subject, &bytes, mode, kept) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(changed(ask.path)),
        created => Ok(created?),
    }
}

fn changed(path: &Path) -> Refused {
    match settled(path) {
        Ok(Found::Missing) => Refused::Gone,
        Ok(found) => Refused::Changed(Box::new(found)),
        Err(FileError::NoPermission) => Refused::OnlyRead(Why::NoPermission),
        Err(FileError::Read(error)) => Refused::Failed(error),
    }
}

fn settled(path: &Path) -> Result<Found, FileError> {
    let mut found = open(path)?;
    for _ in 0..LONGEST_WAIT {
        let before = seen(path);
        thread::sleep(QUIET);
        if before.is_some() && before == seen(path) {
            break;
        }
        found = open(path)?;
    }
    Ok(found)
}

fn seen(path: &Path) -> Option<Seen> {
    fs::metadata(path).ok().map(|known| Seen::of(&known))
}

fn end_of_links(path: &Path) -> io::Result<PathBuf> {
    const MOST_LINKS: usize = 32;
    let mut path = path.to_owned();
    for _ in 0..MOST_LINKS {
        match fs::read_link(&path) {
            Ok(next) => path = path.parent().unwrap_or(Path::new("/")).join(next),
            Err(_) => return Ok(path),
        }
    }
    Err(io::Error::from_raw_os_error(libc::ELOOP))
}

impl From<io::Error> for Refused {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Refused::NoSpace,
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
                Refused::OnlyRead(Why::NoPermission)
            }
            _ if is_missing(&error) => Refused::Gone,
            _ => Refused::Failed(error),
        }
    }
}
