use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::error::FileError;
use crate::form::Form;
use crate::kept::{Kept, Subject};
use crate::open::{Access, Found, Raw, Why, access, is_missing, open, read};
use crate::place::{end_of_links, real};
use crate::stamp::{Seen, Stamp, Sum, sum};
use crate::taken::Taken;

mod exchange;
mod in_place;
mod system;
mod turn;

pub(crate) use exchange::{fresh_name, is_a_fresh_name, remove};
pub(crate) use in_place::overwrite;
pub(crate) use system::{forget_rules, settle};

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
    Done(Saved),
    Blocked,
}

#[derive(Debug)]
pub struct Saved {
    pub stamp: Stamp,
    pub taken: Option<Taken>,
}

pub fn save(ask: &Save<'_>, kept: &Kept) -> Result<Saved, Refused> {
    match tried(ask, kept) {
        Err(Refused::Changed(_) | Refused::Gone) => Err(changed(ask.path)),
        saved => saved,
    }
}

fn tried(ask: &Save<'_>, kept: &Kept) -> Result<Saved, Refused> {
    let target = real(ask.path)?;
    let turn = turn::of(&target);
    let _turn = turn.wait();
    let before = read(&target)?;
    if !before.stamp.same_text(ask.over) {
        return Err(Refused::Changed(Box::new(Found::Missing)));
    }
    let bytes = ask
        .form
        .written(ask.text, &before.bytes)
        .map_err(|name| Refused::OnlyRead(Why::NotUtf8(name)))?;
    if bytes == before.bytes {
        let (stamp, taken) = (before.stamp, None);
        return Ok(Saved { stamp, taken });
    }
    match access(&target, &before.known) {
        Some(Access::Free) => {}
        Some(Access::OnlyRead(why)) => return Err(Refused::OnlyRead(why)),
        None => return Err(Refused::Gone),
    }
    let job = Job {
        target: &target,
        subject: kept.subject(ask.path, &target),
        before: &before,
        sum: sum(&bytes),
        bytes: &bytes,
    };
    let mut mine = kept.mine(job.subject, &bytes, &job.sum);
    let saved = match written(&job, ask.in_place, kept) {
        Err(Refused::NoSpace) if mine.makes_room() => written(&job, ask.in_place, kept)?,
        saved => saved?,
    };
    mine.stands(Some(before.stamp.sum()));
    Ok(saved)
}

fn written(job: &Job<'_>, in_place: bool, kept: &Kept) -> Result<Saved, Refused> {
    if !in_place && exchange::is_possible(job) {
        for staged in [Staged::Apart, Staged::Beside] {
            if let Way::Done(saved) = exchange::write(job, staged, kept)? {
                return Ok(saved);
            }
        }
    }
    let stamp = in_place::write(job, kept)?;
    Ok(Saved { stamp, taken: None })
}

pub fn create(ask: &Create<'_>, kept: &Kept) -> Result<Stamp, Refused> {
    let target = end_of_links(ask.path)?;
    let bytes = ask
        .form
        .written(ask.text, &[])
        .map_err(|name| Refused::OnlyRead(Why::NotUtf8(name)))?;
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder)?;
    }
    let target = real(&target)?;
    let turn = turn::of(&target);
    let _turn = turn.wait();
    let subject = kept.subject(ask.path, &target);
    let mut mine = kept.mine(subject, &bytes, &sum(&bytes));
    let mode = ask.like.map(Stamp::mode);
    let made = || exchange::create(&target, subject, &bytes, mode, kept).map_err(Refused::from);
    let stamp = match made() {
        Err(Refused::NoSpace) if mine.makes_room() => made()?,
        Err(Refused::Changed(_)) => return Err(changed(ask.path)),
        stamp => stamp?,
    };
    mine.stands(None);
    Ok(stamp)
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

impl From<io::Error> for Refused {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Refused::NoSpace,
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
                Refused::OnlyRead(Why::NoPermission)
            }
            ErrorKind::AlreadyExists => Refused::Changed(Box::new(Found::Missing)),
            _ if is_missing(&error) => Refused::Gone,
            _ => Refused::Failed(error),
        }
    }
}
