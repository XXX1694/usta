use std::cmp::Reverse;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};

use crate::error::GitError;

const STAMP: &str = "%Y%m%dT%H%M%SZ";
const KEPT_DAYS: i64 = 30;
const KEPT_PATCHES: usize = 200;

pub(crate) fn write(git_dir: &Path, patch: &[u8]) -> Result<PathBuf, GitError> {
    let folder = git_dir.join("usta").join("reverted");
    fs::create_dir_all(&folder)?;
    let now = Utc::now();
    let stamp = now.format(STAMP);
    let mut number = 1u32;
    loop {
        let path = folder.join(format!("{stamp}-{number}.patch"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(patch)?;
                file.sync_all()?;
                prune(&folder, &path, now);
                return Ok(path);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error.into()),
        }
    }
}

struct Kept {
    path: PathBuf,
    written: DateTime<Utc>,
    number: u32,
}

fn prune(folder: &Path, fresh: &Path, now: DateTime<Utc>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut older: Vec<Kept> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| parse(entry.path()))
        .filter(|patch| patch.path != fresh)
        .collect();
    older.sort_by_key(|patch| Reverse((patch.written, patch.number)));
    let cutoff = now - TimeDelta::days(KEPT_DAYS);
    for (rank, patch) in older.iter().enumerate() {
        if rank + 1 >= KEPT_PATCHES || patch.written < cutoff {
            fs::remove_file(&patch.path).ok();
        }
    }
}

fn parse(path: PathBuf) -> Option<Kept> {
    let name = path.file_name()?.to_str()?.strip_suffix(".patch")?;
    let (stamp, number) = name.rsplit_once('-')?;
    let written = NaiveDateTime::parse_from_str(stamp, STAMP).ok()?.and_utc();
    let number = number.parse().ok()?;
    Some(Kept {
        path,
        written,
        number,
    })
}
