mod alone;
mod apart;
mod by_hand;
mod edits;
mod files;
mod foresee;
mod going;
mod heirs;
mod keepsake;
mod mine;
mod out;
mod points;
mod shadow;
mod stands;
mod texts;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use ade_core::{Checkpoint, Moment, ProvenChange, WentBack};
use chrono::{DateTime, TimeDelta, Utc};

use crate::error::GitError;
use crate::repo;
use files::{Seen, ignored_by_git, seen_by_git};
use points::About;
use shadow::Shadow;

pub use alone::{EarlierStates, StatesStay, earlier_states, forgets_earlier_states};
pub use apart::Apart;
pub(crate) use heirs::hand_over;
pub use keepsake::Keepsake;
pub use out::keeps_no_points_where;
pub(crate) use shadow::{NOBODY, fed, quoted};
pub use stands::Stand;
pub use texts::TextThen;

const KEPT_DAYS: i64 = 30;
const KEPT_IN_A_SESSION: usize = 200;
const LONGEST_NOTE: usize = 120;
const BEFORE_GOING_BACK: &str = "Before going back";
const AFTER_GOING_BACK: &str = "After going back";
const AFTER_THE_TURN: &str = "After the turn";
const AT_WORK_AGAIN: &str = "At work again";

#[derive(Clone, Debug)]
pub struct Checkpoints {
    asked: PathBuf,
    root: PathBuf,
    git_dir: PathBuf,
    common: PathBuf,
    session: String,
    most: usize,
}

impl Checkpoints {
    pub fn of(folder: &Path, session: &str) -> Result<Self, GitError> {
        let plain = |sign: char| sign.is_ascii_alphanumeric() || sign == '-';
        if session.is_empty() || !session.chars().all(plain) {
            return Err(GitError::InvalidName(session.to_owned()));
        }
        let repository = repo::open(folder)?;
        Ok(Self {
            asked: folder.to_path_buf(),
            root: repo::root(&repository)?,
            git_dir: repo::git_dir(&repository)?,
            common: repo::common_dir(&repository)?,
            session: session.to_owned(),
            most: KEPT_IN_A_SESSION,
        })
    }

    pub fn keeping(self, most: usize) -> Self {
        Self { most, ..self }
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
        self.take_at(Moment::Before, note, begun)
    }

    pub fn mark(&self, moment: Moment) -> Result<Checkpoint, GitError> {
        let note = match moment {
            Moment::After => AFTER_THE_TURN,
            Moment::Again => AT_WORK_AGAIN,
            Moment::Before | Moment::Saved => BEFORE_GOING_BACK,
        };
        self.take_at(moment, note, &AtomicBool::new(false))
    }

    fn take_at(
        &self,
        moment: Moment,
        note: &str,
        begun: &AtomicBool,
    ) -> Result<Checkpoint, GitError> {
        let shadow = self.open()?;
        let taken = self.take_in(&shadow, (moment, note), begun)?;
        shadow.sweep(Some((&self.session, self.most)), oldest())?;
        Ok(taken)
    }

    pub fn list(&self) -> Result<Vec<Checkpoint>, GitError> {
        let Some(shadow) = self.existing()? else {
            return Ok(Vec::new());
        };
        let mut kept = shadow.kept(&self.session)?;
        kept.retain(Checkpoint::is_for_a_person);
        Ok(kept)
    }

    pub fn go_back(&self, id: &str) -> Result<WentBack, GitError> {
        self.go_back_as_seen(id, None, &[])
    }

    pub fn go_back_as_seen(
        &self,
        id: &str,
        seen: Option<&str>,
        leave: &[String],
    ) -> Result<WentBack, GitError> {
        let shadow = self.open()?;
        let wanted = shadow.commit(&self.session, id)?;
        let then = shadow.about(&wanted)?;
        let begun = AtomicBool::new(false);
        let saved = self.take_in(&shadow, (Moment::Saved, BEFORE_GOING_BACK), &begun)?;
        let now = shadow.commit(&self.session, &saved.id)?;
        self.is_as_seen(&shadow, (&saved.id, &now), seen)?;
        let way = self.way(&shadow, (&now, &wanted), &then, (&saved.left_out, leave))?;
        let way = self.ground(&shadow, &then).go(&wanted, way)?;
        let _ = self.take_in(&shadow, (Moment::After, AFTER_GOING_BACK), &begun);
        let left_mine = way.kept.iter().filter(|path| leave.contains(path));
        Ok(WentBack {
            left_mine: left_mine.cloned().collect(),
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

    pub fn sweep_the_old(folder: &Path) -> Result<(), GitError> {
        let any = Self::of(folder, "any")?;
        any.existing()?
            .map_or(Ok(()), |shadow| shadow.sweep(None, oldest()))
    }

    fn open(&self) -> Result<Shadow, GitError> {
        Shadow::open(&self.asked, &self.root, &self.git_dir, &self.common)
    }

    fn existing(&self) -> Result<Option<Shadow>, GitError> {
        Shadow::existing(&self.asked, &self.root, &self.git_dir, &self.common)
    }

    fn take_up(&self, shadow: &Shadow) -> Result<Seen, GitError> {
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
            return Ok(seen);
        }
        drop(stay);
        let seen = seen.without_the_unreadable(&self.root);
        shadow.start_anew()?;
        shadow.take_up(&seen.taken, &[])?;
        Ok(seen)
    }

    fn take_in(
        &self,
        shadow: &Shadow,
        (moment, note): (Moment, &str),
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
            let seen = self.take_up(shadow)?;
            let about = About {
                left_out: seen.left_out,
                modes: seen.modes,
                ignored: ignored_by_git(&self.root)?,
                head: shadow.head(),
                late: begun.load(Ordering::SeqCst),
                moment,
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
