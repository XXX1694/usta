use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, Utc};

const BESIDE: [&str; 2] = ["-wal", "-shm"];
const MOST: u32 = 1_000;

pub fn set_aside(file: &Path, now: DateTime<Utc>) -> io::Result<PathBuf> {
    let day = now.with_timezone(&Local).format("%Y-%m-%d").to_string();
    let kept = (1..MOST)
        .map(|turn| named(file, &day, turn))
        .find(|kept| fs::symlink_metadata(kept).is_err())
        .ok_or(io::ErrorKind::AlreadyExists)?;
    for ending in BESIDE {
        match fs::rename(with(file, ending), with(&kept, ending)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    fs::rename(file, &kept)?;
    Ok(kept)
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

fn with(file: &Path, ending: &str) -> PathBuf {
    let mut name = OsString::from(file);
    name.push(ending);
    PathBuf::from(name)
}
