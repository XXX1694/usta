use std::path::Path;
use std::sync::atomic::AtomicBool;

use ade_core::Moment;

use super::heirs::{OBJECTS, move_over};
use super::shadow::{Shadow, text};
use super::{Checkpoints, KEPT_IN_A_SESSION};
use crate::error::GitError;
use crate::repo;

const KEEPSAKES: &str = "refs/usta-kept";
const NOT_TAKEN: &str = "Not taken";
const BEFORE_THE_RETURN: &str = "Before its files came back";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keepsake {
    pub point: String,
    pub print: String,
    pub left_out: Vec<String>,
    pub branch: Option<String>,
    pub made_its_branch: bool,
    pub head: Option<String>,
}

fn name(session: &str, point: &str) -> String {
    format!("{KEEPSAKES}/{session}/{point}")
}

impl Shadow {
    pub(super) fn has_keepsakes(&self) -> Result<bool, GitError> {
        let any = ["for-each-ref", "--count=1", "--format=x", KEEPSAKES];
        Ok(!self.run(&any, &[])?.is_empty())
    }

    fn keepsake(&self, session: &str, point: &str) -> Result<String, GitError> {
        let find = ["rev-parse", "--verify", "--quiet", &name(session, point)];
        let found = self.run(&find, &[]);
        let found = found.map_err(|_| GitError::InvalidName(point.to_owned()))?;
        Ok(text(&found).trim().to_owned())
    }

    fn keepsakes_of(&self, session: &str) -> Result<Vec<String>, GitError> {
        let of_the_session = format!("{KEEPSAKES}/{session}/");
        let list = ["for-each-ref", "--format=%(refname)", &of_the_session];
        let found = text(&self.run(&list, &[])?);
        Ok(found.lines().map(str::to_owned).collect())
    }
}

impl Checkpoints {
    fn at_the_project(project: &Path, session: &str) -> Result<Self, GitError> {
        let mut own = Self::of(project, session)?;
        own.git_dir.clone_from(&own.common);
        Ok(own)
    }

    pub fn print(&self) -> Result<String, GitError> {
        let shadow = self.open()?;
        self.take_up(&shadow)?;
        shadow.tree()
    }

    pub fn keep_for_long(&self, project: &Path, rests_on: &str) -> Result<Keepsake, GitError> {
        let rests_on = repo::revision(rests_on)?;
        let shadow = self.open()?;
        let begun = AtomicBool::new(false);
        let taken = self.take_in(&shadow, (Moment::Saved, NOT_TAKEN), &begun)?;
        let print = shadow.tree()?;
        let commit = shadow.commit(&self.session, &taken.id)?;
        shadow.stand_on_own_feet(&commit, Some(rests_on))?;
        let heir = Self::at_the_project(project, &self.session)?.open()?;
        move_over(&shadow.own(OBJECTS), &heir.own(OBJECTS))?;
        heir.run(
            &["update-ref", &name(&self.session, &taken.id), &commit],
            &[],
        )?;
        Ok(Keepsake {
            point: taken.id,
            print,
            left_out: taken.left_out,
            branch: repo::branch(&repo::open(&self.root)?)?,
            made_its_branch: false,
            head: shadow.head(),
        })
    }

    pub fn has_keepsake(project: &Path, session: &str, point: &str) -> Result<bool, GitError> {
        let Some(shadow) = Self::at_the_project(project, session)?.existing()? else {
            return Ok(false);
        };
        Ok(shadow.keepsake(session, point).is_ok())
    }

    pub fn bring_back(
        project: &Path,
        (session, point): (&str, &str),
        into: &Path,
    ) -> Result<(), GitError> {
        let common = Self::at_the_project(project, session)?.common;
        let place = Self {
            asked: into.to_path_buf(),
            root: repo::root(&repo::open(into)?)?,
            git_dir: common.clone(),
            common,
            session: session.to_owned(),
            most: KEPT_IN_A_SESSION,
        };
        let shadow = place.open()?;
        let wanted = shadow.keepsake(session, point)?;
        let then = shadow.about(&wanted)?;
        shadow.start_anew()?;
        let seen = place.take_up(&shadow)?;
        let now = shadow.tree()?;
        let way = place.way(&shadow, (&now, &wanted), &then, (&seen.left_out, &[]))?;
        let way = place.ground(&shadow, &then).go(&wanted, way);
        shadow.start_anew()?;
        let way = way?;
        let missed: Vec<String> = way.failed.into_iter().chain(way.kept).collect();
        match missed.is_empty() {
            true => Ok(()),
            false => Err(GitError::ChangedMeanwhile(missed)),
        }
    }

    pub(crate) fn returns(
        project: &Path,
        session: &str,
        kept: &Keepsake,
        (into, is_new): (&Path, bool),
    ) -> Result<(), GitError> {
        let own = Self::of(into, session)?;
        if own.print()? == kept.print {
            return Ok(());
        }
        if !is_new {
            own.take(BEFORE_THE_RETURN)?;
        }
        Self::bring_back(project, (session, &kept.point), into)?;
        match own.print()? == kept.print {
            true => Ok(()),
            false => Err(GitError::ChangedMeanwhile(Vec::new())),
        }
    }

    pub fn forget_keepsakes(project: &Path, session: &str) -> Result<(), GitError> {
        let Some(shadow) = Self::at_the_project(project, session)?.existing()? else {
            return Ok(());
        };
        let gone = shadow.keepsakes_of(session)?;
        if gone.is_empty() {
            return Ok(());
        }
        let orders: String = gone.iter().map(|name| format!("delete {name}\n")).collect();
        shadow.run(&["update-ref", "--stdin"], orders.as_bytes())?;
        shadow.tidy()
    }
}
