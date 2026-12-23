use std::path::{Path, PathBuf};

use crate::error::GitError;
use crate::relevance::Relevance;
use crate::repo;
use crate::watch::{Judge, Watch, begin};

const WORKTREES: &str = "worktrees/";

struct Refs {
    common: PathBuf,
}

pub fn watch_history(
    root: &Path,
    on_change: impl Fn() + Send + 'static,
) -> Result<Watch, GitError> {
    let common = repo::common_dir(&repo::open(root)?)?;
    let judge = Refs {
        common: common.clone(),
    };
    begin(&[&common], judge, on_change)
}

impl Judge for Refs {
    fn judge(&self, event: &notify::Result<notify::Event>) -> Relevance {
        let Ok(event) = event else {
            return Relevance::Change;
        };
        let moves = |path: &PathBuf| {
            let inside = path.strip_prefix(&self.common).ok();
            inside.and_then(Path::to_str).is_some_and(moves_a_name)
        };
        if event.need_rescan() || event.paths.iter().any(moves) {
            Relevance::Change
        } else {
            Relevance::Noise
        }
    }
}

fn moves_a_name(inside: &str) -> bool {
    if inside.ends_with(".lock") {
        return false;
    }
    if let Some(place) = inside.strip_prefix(WORKTREES) {
        return !place.contains('/') || place.ends_with("/HEAD") && place.matches('/').count() == 1;
    }
    matches!(inside, "HEAD" | "packed-refs" | "shallow" | "config")
        || ["refs/heads", "refs/remotes", "refs/tags"]
            .iter()
            .any(|folder| inside.starts_with(folder))
}

#[cfg(test)]
mod tests {
    use super::moves_a_name;

    #[test]
    fn only_what_moves_a_name_is_heard() {
        for path in [
            "HEAD",
            "packed-refs",
            "refs/heads/fix/login",
            "refs/remotes/origin/main",
            "worktrees/slot-1/HEAD",
            "worktrees/slot-1",
        ] {
            assert!(moves_a_name(path), "{path}");
        }
        for path in [
            "index",
            "objects/ab/cdef",
            "refs/heads/main.lock",
            "worktrees/slot-1/index",
            "worktrees/slot-1/logs/HEAD",
            "refs/stash",
            "COMMIT_EDITMSG",
            "usta/checkpoints/HEAD",
            "usta/checkpoints/refs/heads/main",
        ] {
            assert!(!moves_a_name(path), "{path}");
        }
    }
}
