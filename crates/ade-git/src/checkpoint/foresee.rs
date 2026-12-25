use std::fs;

use ade_core::{Foreseen, Mine, Stays};

use super::files::{covers, ignored_by_git};
use super::going::{Going, Ground, Way};
use super::points::About;
use super::shadow::Shadow;
use super::{Checkpoints, mine::Hands};
use crate::error::GitError;
use crate::repo;

pub(super) struct Kept<'a> {
    pub(super) left_out: &'a [String],
    pub(super) ignored: &'a [String],
}

impl Kept<'_> {
    fn why(&self, path: &str) -> Stays {
        let place = self.left_out.iter().find(|place| covers(place, path));
        match place {
            Some(place) if place.ends_with('/') => Stays::OwnRepository,
            Some(_) => Stays::TooLarge,
            None if self.ignored.iter().any(|place| covers(place, path)) => Stays::Ignored,
            None => Stays::NotKept,
        }
    }
}

impl Checkpoints {
    pub fn foresee(&self, id: &str) -> Result<Foreseen, GitError> {
        let shadow = self.open()?;
        let wanted = shadow.commit(&self.session, id)?;
        let then = shadow.about(&wanted)?;
        let now = self.take_up(&shadow)?;
        let seen = shadow.tree()?;
        let ignored = ignored_by_git(&self.root)?.unwrap_or_default();
        let left_out = [then.left_out.as_slice(), now.left_out.as_slice()].concat();
        let way = self.way(&shadow, (&seen, &wanted), &then, (&now.left_out, &[]))?;
        let hands = shadow.hands_since(&self.session, id, &seen)?;
        let kept = Kept {
            left_out: &left_out,
            ignored: &ignored,
        };
        let counts = shadow.counted(&wanted)?;
        let commits_stay = then.head != shadow.head();
        Ok(Foreseen {
            counts,
            commits_stay,
            ..self.told(id, seen, (way, hands), &kept)
        })
    }

    pub(super) fn ground<'a>(&'a self, shadow: &'a Shadow, then: &'a About) -> Ground<'a> {
        Ground {
            root: &self.root,
            shadow,
            modes: &then.modes,
        }
    }

    pub(super) fn way(
        &self,
        shadow: &Shadow,
        (from, to): (&str, &str),
        then: &About,
        (left_out, leave): (&[String], &[String]),
    ) -> Result<Way, GitError> {
        let ignored = then.ignored.as_deref().unwrap_or_default();
        let going = Going {
            ground: self.ground(shadow, then),
            now: shadow.known()?.into_iter().collect(),
            unknown_now: &[left_out, leave].concat(),
            unknown_then: &[then.left_out.as_slice(), ignored, leave].concat(),
            may_remove: then.ignored.is_some(),
        };
        going.plan(from, to)
    }

    fn told(
        &self,
        id: &str,
        seen: String,
        (way, hands): (Way, Hands),
        kept: &Kept<'_>,
    ) -> Foreseen {
        let stands = |path: &String| fs::symlink_metadata(self.root.join(path)).is_ok();
        let changes = way.written.iter().chain(&way.removed);
        let mine = changes.filter(|path| hands.mine.contains(*path));
        let mut mine: Vec<Mine> = mine
            .map(|path| Mine {
                path: path.clone(),
                agent_too: hands.agents.contains(path),
            })
            .collect();
        mine.sort_by(|one, other| one.path.cmp(&other.path));
        let named = kept.left_out.iter().chain(kept.ignored);
        let named = named.filter(|path| stands(path));
        let mut stay: Vec<(String, Stays)> = way
            .kept
            .iter()
            .chain(named)
            .map(|path| (path.clone(), kept.why(path)))
            .collect();
        stay.sort_by(|one, other| one.0.cmp(&other.0));
        stay.dedup_by(|one, other| one.0 == other.0);
        let (change, come_again) = way.written.into_iter().partition(stands);
        Foreseen {
            to: id.to_owned(),
            seen,
            change,
            go: way.removed,
            come_again,
            stay,
            mine,
            knows_mine: hands.is_known,
            ..Foreseen::default()
        }
    }

    pub(super) fn is_as_seen(
        &self,
        shadow: &Shadow,
        (saved, now): (&str, &str),
        seen: Option<&str>,
    ) -> Result<(), GitError> {
        let Some(seen) = seen else {
            return Ok(());
        };
        let tree = shadow.tree()?;
        if tree == seen {
            return Ok(());
        }
        let changed = shadow.differences(seen, now).unwrap_or_default();
        shadow.drops(&self.session, saved)?;
        let paths = changed.into_iter().map(|change| change.path);
        Err(GitError::ChangedMeanwhile(
            paths.filter(|path| repo::relative(path).is_ok()).collect(),
        ))
    }
}
