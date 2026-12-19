use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::error::GitError;
use crate::lease::{self, Lease};
use crate::pool::Pool;
use crate::repo;
use crate::run::Git;
use crate::snapshot;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Collected {
    pub removed: Vec<u8>,
    pub kept_dirty: Vec<u8>,
}

enum Verdict {
    Remove,
    Keep,
}

impl Pool {
    pub fn collect(&self, in_use: &[String], older_than: Duration) -> Result<Collected, GitError> {
        let _guard = self.lock()?;
        let main = Git::at(&self.repo);
        main.run(&["worktree", "prune"])?;
        let base = self.base()?;
        let mut collected = Collected::default();
        for index in self.indices()? {
            let Ok(path) = self.existing(index) else {
                continue;
            };
            let lease = lease::read(&self.lease_path(index))?;
            let held = lease
                .as_ref()
                .is_some_and(|lease| in_use.contains(&lease.holder));
            if held || age(&path, lease.as_ref())? < older_than {
                continue;
            }
            match self.judge(&path, base.as_deref())? {
                Verdict::Keep => collected.kept_dirty.push(index),
                Verdict::Remove => {
                    if self.linked(&path).is_some() {
                        main.run(&["worktree", "remove", repo::utf8(&path)?])?;
                    } else {
                        fs::remove_dir_all(&path)?;
                    }
                    lease::clear(&self.lease_path(index))?;
                    collected.removed.push(index);
                }
            }
        }
        Ok(collected)
    }

    fn judge(&self, path: &Path, base: Option<&str>) -> Result<Verdict, GitError> {
        let Some(repo) = self.linked(path) else {
            let has_git_entry = fs::symlink_metadata(path.join(".git")).is_ok();
            return Ok(if has_git_entry {
                Verdict::Keep
            } else {
                Verdict::Remove
            });
        };
        let dirty = !snapshot::statuses(&repo)?.is_empty();
        let unmerged = match base {
            Some(base) => snapshot::ahead(&repo, base)? > 0,
            None => false,
        };
        Ok(if dirty || unmerged {
            Verdict::Keep
        } else {
            Verdict::Remove
        })
    }
}

fn age(path: &Path, lease: Option<&Lease>) -> Result<Duration, GitError> {
    let touched = fs::symlink_metadata(path)?.modified()?;
    let latest = lease.map_or(touched, |lease| lease.taken_at().max(touched));
    Ok(SystemTime::now()
        .duration_since(latest)
        .unwrap_or(Duration::ZERO))
}
