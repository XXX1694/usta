use std::path::Path;

use crate::repo;

const LOCK: &str = "lock";
const YOUNG: i64 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Elsewhere {
    pub stash: Option<String>,
    pub head_went: Option<String>,
}

impl Elsewhere {
    pub fn took_nothing_since(&self, seen: &Self) -> bool {
        self.head_went.is_some() && self == seen
    }

    pub(crate) fn of(repo: &gix::Repository) -> Self {
        let stash = repo.try_find_reference("refs/stash").ok().flatten();
        Self {
            stash: stash.and_then(|stash| Some(stash.try_id()?.to_string())),
            head_went: last_way_of_head(repo),
        }
    }

    pub(crate) fn after_the_files(root: &Path, before: &Self) -> Self {
        let Ok(repo) = repo::open(root) else {
            return Self::default();
        };
        let after = Self::of(&repo);
        let git_writes = repo.index_path().with_extension(LOCK).exists();
        let young_stash = stash_is_young(&repo);
        match after == *before && !git_writes && !young_stash {
            true => after,
            false => Self {
                head_went: None,
                ..after
            },
        }
    }
}

fn stash_is_young(repo: &gix::Repository) -> bool {
    let Some(at) = stash_made_at(repo) else {
        return false;
    };
    let now = ade_core::time::now().timestamp();
    now.saturating_sub(at) < YOUNG
}

fn stash_made_at(repo: &gix::Repository) -> Option<i64> {
    let stash = repo.try_find_reference("refs/stash").ok().flatten()?;
    let id = stash.try_id()?;
    let commit = repo.find_commit(id).ok()?;
    Some(commit.time().ok()?.seconds)
}

fn last_way_of_head(repo: &gix::Repository) -> Option<String> {
    let head = repo.head().ok()?;
    let mut log = head.log_iter();
    let mut lines = log.rev().ok()??.filter_map(Result::ok);
    let went = lines.find(|line| line.previous_oid != line.new_oid)?;
    let at = went.signature.time.seconds;
    Some(format!("{} {} {at}", went.previous_oid, went.new_oid))
}
