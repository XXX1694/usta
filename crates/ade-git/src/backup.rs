use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::error::GitError;

pub(crate) fn write(git_dir: &Path, patch: &[u8]) -> Result<PathBuf, GitError> {
    let folder = git_dir.join("usta").join("reverted");
    fs::create_dir_all(&folder)?;
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ");
    let mut number = 1u32;
    loop {
        let path = folder.join(format!("{stamp}-{number}.patch"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(patch)?;
                file.sync_all()?;
                return Ok(path);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error.into()),
        }
    }
}
