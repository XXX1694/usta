use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::shadow::Shadow;
use super::{Checkpoints, oldest};
use crate::error::GitError;

const NOTES: &str = "by-hand";
const LARGEST: u64 = 512 * 1024;
const MOST: usize = 2_000;

#[derive(Debug, Serialize, Deserialize)]
struct Note {
    at: i64,
    path: String,
}

fn inside(root: &Path, file: &Path) -> Option<String> {
    let folder = fs::canonicalize(file.parent()?).ok()?;
    let path = folder.join(file.file_name()?);
    Some(path.strip_prefix(root).ok()?.to_str()?.to_owned())
}

impl Checkpoints {
    pub fn are_saved_by_hand(folder: &Path, files: &[PathBuf]) -> Result<(), GitError> {
        let any = Self::of(folder, "any")?;
        let Some(shadow) = any.existing()? else {
            return Ok(());
        };
        let root = fs::canonicalize(&any.root)?;
        let at = Utc::now().timestamp_millis();
        let files = files.iter().filter_map(|file| inside(&root, file));
        let notes: Vec<Note> = files.map(|path| Note { at, path }).collect();
        shadow.notes_by_hand(&notes)
    }

    pub fn last_saved_by_hand(
        &self,
        folder: &Path,
        since: DateTime<Utc>,
    ) -> Result<Option<DateTime<Utc>>, GitError> {
        let Some(shadow) = self.existing()? else {
            return Ok(None);
        };
        let (root, folder) = (fs::canonicalize(&self.root)?, fs::canonicalize(folder)?);
        let within = folder.strip_prefix(&root).unwrap_or(Path::new(""));
        let since = since.timestamp_millis();
        let is_here = |note: &Note| note.at > since && Path::new(&note.path).starts_with(within);
        let notes = shadow.by_hand().into_iter();
        let last = notes.filter(is_here).map(|note| note.at).max();
        Ok(last.and_then(DateTime::from_timestamp_millis))
    }
}

impl Shadow {
    fn notes_by_hand(&self, notes: &[Note]) -> Result<(), GitError> {
        let file = self.own(NOTES);
        let is_long = fs::metadata(&file).is_ok_and(|known| known.len() > LARGEST);
        if is_long {
            let mut known = self.by_hand();
            known.retain(|note| note.at >= oldest().timestamp_millis());
            let late = known.split_off(known.len().saturating_sub(MOST));
            fs::write(&file, lines(&late))?;
        }
        let mut file = OpenOptions::new().create(true).append(true).open(file)?;
        file.write_all(lines(notes).as_bytes())?;
        Ok(())
    }

    fn by_hand(&self) -> Vec<Note> {
        let written = fs::read_to_string(self.own(NOTES)).unwrap_or_default();
        let notes = written.lines();
        notes
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    pub(super) fn moments_saved_by_hand(&self, path: &str) -> Vec<DateTime<Utc>> {
        let notes = self.by_hand().into_iter();
        let own = notes.filter(|note| note.path == path);
        own.filter_map(|note| DateTime::from_timestamp_millis(note.at))
            .collect()
    }

    pub(super) fn saved_by_hand_since(&self, moment: DateTime<Utc>) -> HashSet<String> {
        let since = moment.timestamp_millis();
        let notes = self.by_hand().into_iter();
        let late = notes.filter(|note| note.at >= since);
        late.map(|note| note.path).collect()
    }

    pub(super) fn inherits_what_was_saved_by_hand(&self, from: &Self) -> Result<(), GitError> {
        match fs::read(from.own(NOTES)) {
            Ok(notes) => {
                let mut own = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(self.own(NOTES))?;
                own.write_all(&notes)?;
                Ok(())
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

fn lines(notes: &[Note]) -> String {
    let mut lines = String::new();
    for note in notes {
        if let Ok(line) = serde_json::to_string(note) {
            lines.push_str(&line);
            lines.push('\n');
        }
    }
    lines
}
