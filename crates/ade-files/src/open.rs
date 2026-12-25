use std::ffi::CString;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind, Read as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::error::FileError;
use crate::form::{self, Encoding, Form};
use crate::place::real;
use crate::stamp::{Seen, Stamp};

const LARGEST: u64 = 50 * 1024 * 1024;
const HEAD: usize = 8_000;
const TRIES: usize = 5;

#[derive(Clone, Debug)]
pub struct Opened {
    pub text: Arc<str>,
    pub form: Form,
    pub stamp: Stamp,
    pub access: Access,
    pub leads_to: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub enum Found {
    Text(Opened),
    Picture(Arc<[u8]>),
    Binary(u64),
    TooLarge(u64),
    Folder,
    Special,
    Missing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Free,
    OnlyRead(Why),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NotUtf8(&'static str),
    NoPermission,
    Locked,
}

pub fn open(path: &Path) -> Result<Found, FileError> {
    let known = match fs::metadata(path) {
        Ok(known) => known,
        Err(error) if is_missing(&error) => return Ok(Found::Missing),
        Err(error) => return Err(error.into()),
    };
    if known.is_dir() {
        return Ok(Found::Folder);
    }
    if !known.is_file() {
        return Ok(Found::Special);
    }
    if known.len() > LARGEST {
        return Ok(Found::TooLarge(known.len()));
    }
    match read(path) {
        Ok(raw) => Ok(sorted(path, raw)),
        Err(error) if is_missing(&error) => Ok(Found::Missing),
        Err(error) => Err(error.into()),
    }
}

pub fn open_after(path: &Path, known: &Stamp) -> Result<Option<Found>, FileError> {
    if fs::metadata(path).is_ok_and(|now| known.is_untouched(&now)) {
        return Ok(None);
    }
    Ok(match open(path)? {
        Found::Text(opened) if opened.stamp.same_text(known) => None,
        found => Some(found),
    })
}

pub(crate) struct Raw {
    pub(crate) bytes: Vec<u8>,
    pub(crate) known: Metadata,
    pub(crate) stamp: Stamp,
}

pub(crate) fn read(path: &Path) -> io::Result<Raw> {
    let mut left = TRIES;
    loop {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)?;
        let raw = read_from(&file)?;
        left -= 1;
        if raw.stamp.is_untouched(&raw.known) || left == 0 {
            return Ok(raw);
        }
    }
}

pub(crate) fn read_from(file: &File) -> io::Result<Raw> {
    use std::os::unix::fs::MetadataExt as _;

    let before = Seen::of(&file.metadata()?);
    let mut bytes = Vec::new();
    file.take(LARGEST + 1).read_to_end(&mut bytes)?;
    let known = file.metadata()?;
    let seen = Some(Seen::of(&known)).filter(|after| *after == before);
    let stamp = Stamp::new(&bytes, known.mode(), seen);
    Ok(Raw {
        bytes,
        known,
        stamp,
    })
}

fn sorted(path: &Path, raw: Raw) -> Found {
    let size = raw.bytes.len() as u64;
    if size > LARGEST {
        return Found::TooLarge(size);
    }
    if is_picture(&raw.bytes) {
        return Found::Picture(raw.bytes.into());
    }
    let head = &raw.bytes[..raw.bytes.len().min(HEAD)];
    if head.contains(&0) && !form::is_wide(head) {
        return Found::Binary(size);
    }
    let (text, form) = Form::read(&raw.bytes);
    let access = match form.encoding {
        Encoding::Other(name) => Some(Access::OnlyRead(Why::NotUtf8(name))),
        Encoding::Utf8 => access(path, &raw.known),
    };
    let Some(access) = access else {
        return Found::Missing;
    };
    Found::Text(Opened {
        text: text.into(),
        form,
        stamp: raw.stamp,
        access,
        leads_to: leads_to(path),
    })
}

fn is_picture(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(HEAD)];
    let named = |start: &[u8]| head.starts_with(start);
    named(b"\x89PNG\r\n\x1A\n")
        || named(b"\xFF\xD8\xFF")
        || named(b"GIF87a")
        || named(b"GIF89a")
        || named(b"II*\0")
        || named(b"MM\0*")
        || named(b"\0\0\x01\0")
        || (named(b"RIFF") && head.get(8..12) == Some(b"WEBP"))
        || (named(b"BM") && head.contains(&0))
}

fn leads_to(path: &Path) -> Option<PathBuf> {
    fs::symlink_metadata(path)
        .is_ok_and(|known| known.is_symlink())
        .then(|| real(path).ok())
        .flatten()
}

pub(crate) fn access(path: &Path, known: &Metadata) -> Option<Access> {
    if is_locked(known) {
        return Some(Access::OnlyRead(Why::Locked));
    }
    let may_write = CString::new(path.as_os_str().as_bytes())
        .is_ok_and(|path| unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0);
    if may_write {
        return Some(Access::Free);
    }
    let is_there = !is_missing(&io::Error::last_os_error());
    is_there.then_some(Access::OnlyRead(Why::NoPermission))
}

#[cfg(target_os = "macos")]
fn is_locked(known: &Metadata) -> bool {
    use std::os::macos::fs::MetadataExt as _;

    const LOCKS: u32 = libc::UF_IMMUTABLE | libc::UF_APPEND | libc::SF_IMMUTABLE | libc::SF_APPEND;
    known.st_flags() & LOCKS != 0
}

#[cfg(not(target_os = "macos"))]
fn is_locked(_known: &Metadata) -> bool {
    false
}

pub(crate) fn is_missing(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_deleted_before_its_rights_are_asked_is_gone_and_not_closed() {
        let folder = tempfile::TempDir::new().unwrap();
        let path = folder.path().join("total.txt");
        fs::write(&path, b"one\n").unwrap();
        let known = fs::metadata(&path).unwrap();
        assert_eq!(access(&path, &known), Some(Access::Free));
        fs::remove_file(&path).unwrap();
        assert_eq!(access(&path, &known), None);
    }
}
