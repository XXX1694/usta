mod files;
mod going;
mod points;
mod shadow;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use ade_core::{Checkpoint, ProvenChange, WentBack};
use chrono::{DateTime, TimeDelta, Utc};

use crate::error::GitError;
use crate::repo;
use files::{ignored_by_git, seen_by_git};
use going::Going;
use points::About;
use shadow::Shadow;

const KEPT_DAYS: i64 = 7;
const KEPT_IN_A_SESSION: usize = 50;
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

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn warm_up(&self) -> Result<(), GitError> {
        self.take_up(&self.open()?).map(drop)
    }

    pub fn take(&self, note: &str) -> Result<Checkpoint, GitError> {
        self.take_while(note, &AtomicBool::new(false))
    }

    pub fn take_while(&self, note: &str, begun: &AtomicBool) -> Result<Checkpoint, GitError> {
        let shadow = self.open()?;
        let taken = self.take_in(&shadow, note, begun)?;
        shadow.sweep(Some((&self.session, KEPT_IN_A_SESSION)), oldest())?;
        Ok(taken)
    }

    pub fn list(&self) -> Result<Vec<Checkpoint>, GitError> {
        self.existing()?
            .map_or_else(|| Ok(Vec::new()), |shadow| shadow.kept(&self.session))
    }

    pub fn go_back(&self, id: &str) -> Result<WentBack, GitError> {
        let shadow = self.open()?;
        let wanted = shadow.commit(&self.session, id)?;
        let then = shadow.about(&wanted)?;
        let saved = self.take_in(&shadow, BEFORE_GOING_BACK, &AtomicBool::new(false))?;
        let now = shadow.commit(&self.session, &saved.id)?;
        let may_remove = then.ignored.is_some();
        let unknown_then = [then.left_out, then.ignored.unwrap_or_default()].concat();
        let going = Going {
            root: &self.root,
            shadow: &shadow,
            now: shadow.known()?.into_iter().collect(),
            unknown_now: &saved.left_out,
            unknown_then: &unknown_then,
            may_remove,
        };
        let way = going.plan(&now, &wanted)?;
        let way = going.go(&wanted, way)?;
        Ok(WentBack {
            to: id.to_owned(),
            commits_stay: then.head != shadow.head(),
            saved,
            written: way.written,
            removed: way.removed,
            kept: way.kept,
            failed: way.failed,
        })
    }

    pub fn changes_since(&self, id: &str) -> Result<Vec<ProvenChange>, GitError> {
        let shadow = self.open()?;
        let then = shadow.commit(&self.session, id)?;
        self.take_up(&shadow)?;
        shadow.counted(&then)
    }

    pub fn forget(&self) -> Result<(), GitError> {
        self.existing()?
            .map_or(Ok(()), |shadow| shadow.drop_all_of(&self.session))
    }

    pub fn forget_everybody(folder: &Path) -> Result<(), GitError> {
        let any = Self::of(folder, "any")?;
        any.existing()?.map_or(Ok(()), Shadow::vanish)
    }

    pub fn sweep_the_old(folder: &Path) -> Result<(), GitError> {
        let any = Self::of(folder, "any")?;
        any.existing()?
            .map_or(Ok(()), |shadow| shadow.sweep(None, oldest()))
    }

    fn open(&self) -> Result<Shadow, GitError> {
        Shadow::open(&self.root, &self.git_dir, &self.common)
    }

    fn existing(&self) -> Result<Option<Shadow>, GitError> {
        Shadow::existing(&self.root, &self.git_dir, &self.common)
    }

    fn take_up(&self, shadow: &Shadow) -> Result<Vec<String>, GitError> {
        let seen = seen_by_git(&self.root)?;
        let stay: std::collections::HashSet<&str> = seen.taken.iter().map(String::as_str).collect();
        let known = shadow.known()?;
        let gone = |stay: &std::collections::HashSet<&str>| -> Vec<String> {
            known
                .iter()
                .filter(|path| !stay.contains(path.as_str()))
                .cloned()
                .collect()
        };
        if shadow.take_up(&seen.taken, &gone(&stay)).is_ok() {
            return Ok(seen.left_out);
        }
        drop(stay);
        let seen = seen.without_the_unreadable(&self.root);
        shadow.start_anew()?;
        shadow.take_up(&seen.taken, &[])?;
        Ok(seen.left_out)
    }

    fn take_in(
        &self,
        shadow: &Shadow,
        note: &str,
        begun: &AtomicBool,
    ) -> Result<Checkpoint, GitError> {
        let note: String = note
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(LONGEST_NOTE)
            .collect();
        let keep = || {
            let about = About {
                left_out: self.take_up(shadow)?,
                ignored: ignored_by_git(&self.root)?,
                head: shadow.head(),
                late: begun.load(Ordering::SeqCst),
            };
            shadow.keep(&self.session, milliseconds(), &note, &about)
        };
        keep().or_else(|_| {
            shadow.start_anew()?;
            keep()
        })
    }
}

fn oldest() -> DateTime<Utc> {
    Utc::now() - TimeDelta::days(KEPT_DAYS)
}

fn milliseconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| u64::try_from(since.as_millis()).ok())
        .unwrap_or_default()
}
