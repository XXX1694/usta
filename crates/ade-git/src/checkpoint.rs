mod shadow;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ade_core::{Checkpoint, ProvenChange, WentBack};
use chrono::{TimeDelta, Utc};

use crate::error::GitError;
use crate::repo;
use shadow::Shadow;

const KEPT_DAYS: i64 = 7;
const KEPT_IN_A_SESSION: usize = 50;
const LARGEST_FILE: u64 = 32 * 1024 * 1024;
const MOST_NEW_BYTES: u64 = 512 * 1024 * 1024;
const MOST_NEW_FILES: usize = 20_000;
const LONGEST_NOTE: usize = 120;
const BEFORE_GOING_BACK: &str = "Before going back";

#[derive(Clone, Debug)]
pub struct Checkpoints {
    root: PathBuf,
    git_dir: PathBuf,
    common: PathBuf,
    session: String,
}

impl Checkpoints {
    pub fn of(folder: &Path, session: &str) -> Result<Self, GitError> {
        let plain = |sign: char| sign.is_ascii_alphanumeric() || sign == '-';
        if session.is_empty() || !session.chars().all(plain) {
            return Err(GitError::InvalidName(session.to_owned()));
        }
        let repository = repo::open(folder)?;
        Ok(Self {
            root: repo::root(&repository)?,
            git_dir: repo::git_dir(&repository)?,
            common: repo::common_dir(&repository)?,
            session: session.to_owned(),
        })
    }

    pub fn take(&self, note: &str) -> Result<Checkpoint, GitError> {
        let shadow = Shadow::open(&self.root, &self.git_dir, &self.common)?;
        let taken = self.take_in(&shadow, note)?;
        self.sweep(&shadow)?;
        Ok(taken)
    }

    pub fn list(&self) -> Result<Vec<Checkpoint>, GitError> {
        let Some(shadow) = Shadow::existing(&self.root, &self.git_dir)? else {
            return Ok(Vec::new());
        };
        shadow.kept(&self.session)
    }

    pub fn go_back(&self, id: &str) -> Result<WentBack, GitError> {
        let shadow = Shadow::open(&self.root, &self.git_dir, &self.common)?;
        let wanted = shadow.commit(&self.session, id)?;
        let saved = self.take_in(&shadow, BEFORE_GOING_BACK)?;
        let now = shadow.commit(&self.session, &saved.id)?;
        let untouchable: BTreeSet<&str> = saved.left_out.iter().map(String::as_str).collect();
        let (mut written, mut removed, mut kept) = (Vec::new(), Vec::new(), Vec::new());
        for change in shadow.differences(&now, &wanted)? {
            if untouchable.contains(change.path.as_str()) {
                kept.push(change.path);
            } else if change.is_gone {
                removed.push(change.path);
            } else {
                written.push(change.path);
            }
        }
        for path in &removed {
            self.remove(path)?;
        }
        shadow.write_files(&wanted, &written)?;
        let commits_stay = shadow.head_of(&wanted)? != shadow.head_of(&now)?;
        Ok(WentBack {
            to: id.to_owned(),
            saved,
            written,
            removed,
            kept,
            commits_stay,
        })
    }

    pub fn changes_since(&self, id: &str) -> Result<Vec<ProvenChange>, GitError> {
        let shadow = Shadow::open(&self.root, &self.git_dir, &self.common)?;
        let then = shadow.commit(&self.session, id)?;
        self.take_up(&shadow)?;
        shadow.counted(&then)
    }

    pub fn forget(&self) -> Result<(), GitError> {
        match Shadow::existing(&self.root, &self.git_dir)? {
            Some(shadow) => shadow.drop_all(&self.session),
            None => Ok(()),
        }
    }

    fn take_up(&self, shadow: &Shadow) -> Result<Vec<String>, GitError> {
        let changed = shadow.changed()?;
        let mut left_out = Vec::new();
        let mut taken = Vec::new();
        let mut gone = Vec::new();
        let mut bytes = 0_u64;
        for path in changed {
            let there = fs::symlink_metadata(self.root.join(&path));
            let Some(about) = there.ok().filter(|_| !self.lies_beyond_a_link(&path)) else {
                gone.push(path);
                continue;
            };
            let size = about.len();
            if size > LARGEST_FILE {
                left_out.push(path);
            } else {
                bytes = bytes.saturating_add(size);
                taken.push(path);
            }
        }
        if bytes > MOST_NEW_BYTES || taken.len() > MOST_NEW_FILES {
            return Err(GitError::TooMuchToKeep {
                files: taken.len(),
                megabytes: bytes / (1024 * 1024),
            });
        }
        shadow.take_up(&taken, &[gone, left_out.clone()].concat())?;
        Ok(left_out)
    }

    fn take_in(&self, shadow: &Shadow, note: &str) -> Result<Checkpoint, GitError> {
        let left_out = self.take_up(shadow)?;
        let note: String = note
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(LONGEST_NOTE)
            .collect();
        let id = shadow.free_id(&self.session, milliseconds())?;
        shadow.keep(&self.session, &id, &note, &left_out)
    }

    fn lies_beyond_a_link(&self, path: &str) -> bool {
        let mut folder = Path::new(path).parent();
        while let Some(inside) = folder.filter(|inside| !inside.as_os_str().is_empty()) {
            let about = fs::symlink_metadata(self.root.join(inside));
            if about.is_ok_and(|about| about.is_symlink()) {
                return true;
            }
            folder = inside.parent();
        }
        false
    }

    fn remove(&self, path: &str) -> Result<(), GitError> {
        if self.lies_beyond_a_link(repo::relative(path)?) {
            return Ok(());
        }
        let file = self.root.join(path);
        match fs::remove_file(&file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
        let mut folder = file.parent();
        while let Some(empty) = folder.filter(|folder| *folder != self.root) {
            if fs::remove_dir(empty).is_err() {
                break;
            }
            folder = empty.parent();
        }
        Ok(())
    }

    fn sweep(&self, shadow: &Shadow) -> Result<(), GitError> {
        let oldest = Utc::now() - TimeDelta::days(KEPT_DAYS);
        shadow.sweep(&self.session, KEPT_IN_A_SESSION, oldest)
    }
}

fn milliseconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| u64::try_from(since.as_millis()).ok())
        .unwrap_or_default()
}
