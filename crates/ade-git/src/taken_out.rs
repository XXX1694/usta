use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use chrono::Local;

use crate::error::GitError;
use crate::pool::Pool;
use crate::{repo, usage};

const SHELF: &str = "kept";
const STAMP: &str = "%Y-%m-%d %H-%M";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakenOut {
    pub path: PathBuf,
    pub bytes: u64,
}

impl Pool {
    pub fn taken_out(&self) -> Result<Vec<TakenOut>, GitError> {
        let entries = match fs::read_dir(self.home.join(SHELF)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        let mut folders = Vec::new();
        for entry in entries {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let path = entry.path();
                let bytes = usage::bytes(&path)?;
                folders.push(TakenOut { path, bytes });
            }
        }
        folders.sort_unstable_by(|one, other| one.path.cmp(&other.path));
        Ok(folders)
    }

    pub(crate) fn place_for(&self, slot: &Path) -> Result<PathBuf, GitError> {
        let branch = self.linked(slot).map(|repo| repo::branch(&repo));
        let branch = branch.transpose()?.flatten().unwrap_or_default();
        let name = format!(
            "{} {}",
            branch.replace('/', "-"),
            Local::now().format(STAMP)
        );
        let name = name.trim();
        let shelf = self.home.join(SHELF);
        fs::create_dir_all(&shelf)?;
        let mut place = shelf.join(name);
        let mut number = 2;
        while let Err(error) = fs::create_dir(&place) {
            if error.kind() != ErrorKind::AlreadyExists {
                return Err(error.into());
            }
            place = shelf.join(format!("{name} {number}"));
            number += 1;
        }
        Ok(place)
    }
}
