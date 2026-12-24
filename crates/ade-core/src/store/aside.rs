use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, Utc};

pub(super) const HALF_WRITTEN: &str = "-journal";
pub(super) const BESIDE: [&str; 2] = ["-wal", "-shm"];
const MOST: u32 = 1_000;

pub fn set_aside(file: &Path, now: DateTime<Utc>) -> io::Result<PathBuf> {
    let kept = free_name(file, now)?;
    for ending in BESIDE {
        match fs::rename(with(file, ending), with(&kept, ending)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    fs::rename(file, &kept)?;
    Ok(kept)
}

pub(super) fn free_name(file: &Path, now: DateTime<Utc>) -> io::Result<PathBuf> {
    let day = now.with_timezone(&Local).format("%Y-%m-%d").to_string();
    (1..MOST)
        .map(|turn| named(file, &day, turn))
        .find(|kept| fs::symlink_metadata(kept).is_err())
        .ok_or_else(|| io::ErrorKind::AlreadyExists.into())
}

fn named(file: &Path, day: &str, turn: u32) -> PathBuf {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let ending = file
        .extension()
        .map(|ending| format!(".{}", ending.to_string_lossy()))
        .unwrap_or_default();
    let turn = match turn {
        1 => String::new(),
        turn => format!("-{turn}"),
    };
    file.with_file_name(format!("{stem}-{day}{turn}{ending}"))
}

pub(super) fn with(file: &Path, ending: &str) -> PathBuf {
    let mut name = OsString::from(file);
    name.push(ending);
    PathBuf::from(name)
}
