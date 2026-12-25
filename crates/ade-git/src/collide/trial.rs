use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::Held;
use super::made::is_made_by_a_tool;
use super::room::Room;
use crate::diff::Stamp;
use crate::error::GitError;

const LARGEST: u64 = 8 * 1024 * 1024;
const MOST_ALONG: usize = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Met {
    pub path: String,
    pub places: u32,
}

impl Met {
    pub fn collides(&self) -> bool {
        self.places > 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Side {
    pub(super) root: PathBuf,
    pub(super) head: String,
    pub(super) base: String,
    pub(super) taken: BTreeMap<String, Option<Stamp>>,
}

impl Side {
    fn of(held: &Held, shared: &BTreeSet<String>) -> Self {
        let is_there = |stamp: &Option<Stamp>| stamp.is_some();
        let shares = |path: &String| shared.contains(path);
        let mut taken: BTreeMap<String, Option<Stamp>> = BTreeMap::new();
        let loose = held.loose.iter().filter(|(_, stamp)| !is_large(stamp));
        let (near, others): (Vec<_>, Vec<_>) = loose.partition(|(path, _)| shares(path));
        let may_have_moved = near.iter().any(|(_, stamp)| !is_there(stamp));
        let along = others.into_iter().filter(|_| may_have_moved);
        for (path, stamp) in near.into_iter().chain(along.take(MOST_ALONG)) {
            taken.insert(path.clone(), *stamp);
        }
        Self {
            root: held.root.clone(),
            head: held.head.clone(),
            base: held.base.clone(),
            taken,
        }
    }
}

fn is_large(stamp: &Option<Stamp>) -> bool {
    stamp.is_some_and(|stamp| stamp.bytes() > LARGEST)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trial {
    common: PathBuf,
    shared: Vec<String>,
    unread: Vec<String>,
    one: Side,
    other: Side,
}

impl Trial {
    pub fn of(one: &Held, other: &Held) -> Option<Self> {
        if !one.is_another_copy_than(other) {
            return None;
        }
        let shared = one.shared_with(other);
        if shared.is_empty() {
            return None;
        }
        let large = |held: &Held, path: &String| held.loose.get(path).is_some_and(is_large);
        let (unread, read): (Vec<String>, Vec<String>) = shared
            .iter()
            .filter(|path| !path.contains('\n'))
            .cloned()
            .partition(|path| large(one, path) || large(other, path));
        Some(Self {
            common: one.common.clone(),
            one: Side::of(one, &shared),
            other: Side::of(other, &shared),
            shared: read,
            unread,
        })
    }

    pub fn run(&self) -> Result<Vec<Met>, GitError> {
        let room = Room::beside(&self.one.root, &self.common)?;
        let one = room.commit(&self.one, "one")?;
        let other = room.commit(&self.other, "other")?;
        let mut places = room.clashes(&one, &other)?;
        if !places.is_empty() && self.one.base != self.other.base {
            for already in [
                room.clashes(&one, &self.other.base)?,
                room.clashes(&self.one.base, &other)?,
            ] {
                for (path, known) in already {
                    places
                        .entry(path)
                        .and_modify(|count| *count = count.saturating_sub(known));
                }
            }
            places.retain(|_, count| *count > 0);
        }
        let apart = self.only_shared(&room, [&one, &other], &places)?;
        let clashes = places
            .into_iter()
            .map(|(path, places)| Met { path, places });
        let apart = apart.into_iter().map(|path| Met { path, places: 0 });
        let mut met: Vec<Met> = clashes.chain(apart).collect();
        met.sort_by_key(|met| {
            let is_made = is_made_by_a_tool(&met.path);
            (is_made, u32::MAX - met.places)
        });
        Ok(met)
    }

    fn only_shared(
        &self,
        room: &Room<'_>,
        [one, other]: [&str; 2],
        clashes: &BTreeMap<String, u32>,
    ) -> Result<Vec<String>, GitError> {
        let quiet = self.shared.iter().chain(&self.unread);
        let quiet = quiet.filter(|path| !clashes.contains_key(*path));
        let quiet: Vec<String> = quiet
            .filter(|path| !is_made_by_a_tool(path))
            .cloned()
            .collect();
        if quiet.is_empty() {
            return Ok(quiet);
        }
        let parted = room.where_they_part(one, other)?;
        let contents = room.contents([&parted, one, other], &quiet)?;
        let generated = room.said_to_be_generated(&quiet)?;
        let both = quiet.into_iter().zip(contents);
        let both = both.filter(|(path, [before, one, other])| {
            let both_changed = one != before && other != before && one != other;
            (both_changed || self.unread.contains(path)) && !generated.contains(path)
        });
        Ok(both.map(|(path, _)| path).collect())
    }
}
