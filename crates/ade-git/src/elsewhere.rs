use std::path::Path;

use crate::repo;

const LOCK: &str = "lock";
const YOUNG: i64 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Elsewhere {
    pub stash: Option<String>,
    pub stash_made_at: Option<i64>,
    pub stash_holds: Vec<String>,
    pub head_went: Option<String>,
}

impl Elsewhere {
    pub fn took_nothing_since(&self, seen: &Self) -> bool {
        self.head_went.is_some() && self == seen
    }

    pub fn holds_since(&self, path: &str, made_at: i64) -> bool {
        let came_since = self.stash_made_at.is_some_and(|stashed| stashed >= made_at);
        came_since && self.stash_holds.iter().any(|held| held == path)
    }

    pub(crate) fn of(repo: &gix::Repository) -> Self {
        Self::read(repo, None)
    }

    fn read(repo: &gix::Repository, before: Option<&Self>) -> Self {
        let top = top_of_the_stash(repo);
        let stash = top.map(|top| top.to_string());
        let stashed = top.and_then(|top| repo.find_commit(top).ok());
        let stashed = stashed.as_ref();
        let known = before.filter(|before| before.stash == stash);
        Self {
            stash_made_at: stashed.and_then(|stashed| Some(stashed.time().ok()?.seconds)),
            stash_holds: match known {
                Some(known) => known.stash_holds.clone(),
                None => stashed.map_or_else(Vec::new, |stashed| held_by(repo, stashed)),
            },
            stash,
            head_went: last_way_of_head(repo),
        }
    }

    pub(crate) fn after_the_files(root: &Path, before: &Self) -> Self {
        let Ok(repo) = repo::open(root) else {
            return Self::default();
        };
        let after = Self::read(&repo, Some(before));
        let git_writes = repo.index_path().with_extension(LOCK).exists();
        let young_stash = after.stash_made_at.is_some_and(is_young);
        match after == *before && !git_writes && !young_stash {
            true => after,
            false => Self {
                head_went: None,
                ..after
            },
        }
    }
}

fn is_young(made_at: i64) -> bool {
    let now = ade_core::time::now().timestamp();
    now.saturating_sub(made_at) < YOUNG
}

fn top_of_the_stash(repo: &gix::Repository) -> Option<gix::Id<'_>> {
    let stash = repo.try_find_reference("refs/stash").ok().flatten()?;
    stash.try_id()
}

fn held_by(repo: &gix::Repository, stashed: &gix::Commit<'_>) -> Vec<String> {
    let tree_of = |id: gix::Id<'_>| repo.find_commit(id).ok()?.tree().ok();
    let mut parents = stashed.parent_ids();
    let base = parents.next().and_then(tree_of);
    let untracked = parents.nth(1).and_then(tree_of);
    let sides = [(base.as_ref(), stashed.tree().ok()), (None, untracked)];
    let mut held = Vec::new();
    for (before, after) in sides {
        let Some(after) = after else {
            continue;
        };
        let plain = gix::diff::Options::default().with_rewrites(None);
        let changed = repo.diff_tree_to_tree(before, &after, plain);
        let files = changed.iter().flatten();
        let files = files.filter(|change| !change.entry_mode_and_id().0.is_tree());
        held.extend(files.map(|change| repo::text(change.location())));
    }
    held.sort();
    held.dedup();
    held
}

fn last_way_of_head(repo: &gix::Repository) -> Option<String> {
    let head = repo.head().ok()?;
    let mut log = head.log_iter();
    let mut lines = log.rev().ok()??.filter_map(Result::ok);
    let went = lines.find(|line| line.previous_oid != line.new_oid)?;
    let at = went.signature.time.seconds;
    Some(format!("{} {} {at}", went.previous_oid, went.new_oid))
}
