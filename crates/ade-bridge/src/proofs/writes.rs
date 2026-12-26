use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use ade_core::{Proof, SessionId};
use ade_git::Checkpoints;
use ade_project::OwnConfigs;
use chrono::{DateTime, Utc};

pub(super) struct Write {
    file: PathBuf,
    is_gone: bool,
    came_at: Option<DateTime<Utc>>,
    pub(super) at: DateTime<Utc>,
}

pub(super) fn top_of(folder: &Path) -> PathBuf {
    let root = Checkpoints::of(folder, "any").map(|kept| kept.root().to_path_buf());
    root.unwrap_or_else(|_| folder.to_path_buf())
}

pub(super) fn placed(root: &Path, path: &str) -> PathBuf {
    let file = root.join(path);
    if file.starts_with(root) {
        return file;
    }
    let within = || {
        let folder = fs::canonicalize(file.parent()?).ok()?;
        let real = folder.join(file.file_name()?);
        let root_itself = fs::canonicalize(root).ok()?;
        Some(root.join(real.strip_prefix(root_itself).ok()?))
    };
    within().unwrap_or(file)
}

pub(super) fn writes_of<'a>(
    folder: &Path,
    files: impl IntoIterator<Item = &'a str>,
    own_configs: &OwnConfigs,
) -> Vec<Write> {
    let root = top_of(folder);
    let files = files.into_iter().map(|path| placed(&root, path));
    let by_somebody = files.filter(|file| !own_configs.wrote(file));
    by_somebody
        .filter_map(|file| write_of(file, &root))
        .collect()
}

fn write_of(file: PathBuf, root: &Path) -> Option<Write> {
    let own = fs::symlink_metadata(&file).ok();
    let is_gone = own.is_none();
    let above = || {
        file.ancestors()
            .skip(1)
            .take_while(|place| *place != root)
            .chain([root])
            .find_map(|place| fs::symlink_metadata(place).ok())
    };
    let there = own.or_else(above)?;
    let nanoseconds = u32::try_from(there.ctime_nsec()).unwrap_or_default();
    let moved = DateTime::from_timestamp(there.ctime(), nanoseconds)?;
    let at = by_the_clock_of_usta(moved.max(there.modified().ok()?.into()));
    let came_at = match is_gone {
        true => Some(at),
        false => there.created().ok().map(DateTime::from),
    };
    Some(Write {
        file,
        is_gone,
        came_at,
        at,
    })
}

fn by_the_clock_of_usta(at: DateTime<Utc>) -> DateTime<Utc> {
    DateTime::from_timestamp_millis(at.timestamp_millis()).unwrap_or(at)
}

struct Before {
    root: PathBuf,
    edited: HashSet<PathBuf>,
    kept: Option<Checkpoints>,
}

impl Before {
    fn had(&self, write: &Write, came_at: DateTime<Utc>) -> bool {
        if write.is_gone {
            return false;
        }
        let path = write.file.strip_prefix(&self.root).ok();
        let Some((kept, path)) = self.kept.as_ref().zip(path.and_then(Path::to_str)) else {
            return true;
        };
        self.edited.contains(&write.file)
            || kept.texts_of(path, None).map_or(true, |texts| {
                texts.iter().any(|then| {
                    let was_there = then.text.is_some() || !then.is_known;
                    was_there && then.point.taken_at < came_at
                })
            })
    }
}

pub(super) fn last_by_others(
    proof: &Proof,
    folder: &Path,
    writes: &[Write],
) -> Option<DateTime<Utc>> {
    let root = top_of(folder);
    let edited = proof.changes.iter();
    let edited = edited.map(|change| placed(&root, &change.path));
    let before = Before {
        edited: edited.collect(),
        kept: Checkpoints::of(folder, &proof.session_id.to_string()).ok(),
        root,
    };
    let is_theirs = |write: &&Write| {
        let is_new = |came_at: &DateTime<Utc>| {
            proof.is_written_by_its_checks(write.at, Some(*came_at)) && !before.had(write, *came_at)
        };
        proof.is_written_by_its_checks(write.at, None) || write.came_at.as_ref().is_some_and(is_new)
    };
    let by_others = writes.iter().filter(|write| !is_theirs(write));
    let by_others = by_others.map(|write| write.at).max();
    by_others.max(last_by_hand(folder, proof.session_id, proof.began_at))
}

pub(super) fn last_by_hand(
    folder: &Path,
    session: SessionId,
    since: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let kept = Checkpoints::of(folder, &session.to_string()).ok()?;
    let last = kept.last_saved_by_hand(folder, since);
    last.inspect_err(|error| tracing::debug!(%error, "nobody knows what was saved by hand"))
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_is_never_later_than_the_moment_after_it() {
        let place = tempfile::tempdir().unwrap();
        for round in 0..50 {
            let file = place.path().join(format!("{round}.txt"));
            fs::write(&file, "coverage\n").unwrap();
            let ended = ade_core::time::now();
            let write = write_of(file, place.path()).unwrap();
            assert!(write.at <= ended, "{} after {ended}", write.at);
        }
    }

    #[test]
    fn a_file_named_by_another_way_to_the_project_is_the_same_file() {
        let place = tempfile::tempdir().unwrap();
        let (shop, link) = (place.path().join("shop"), place.path().join("link"));
        fs::create_dir_all(shop.join("src")).unwrap();
        std::os::unix::fs::symlink(&shop, &link).unwrap();
        let there = shop.join("src/cart.rs");
        for path in [
            "src/cart.rs".to_owned(),
            there.display().to_string(),
            link.join("src/cart.rs").display().to_string(),
        ] {
            assert_eq!(placed(&shop, &path), there, "{path}");
        }
        let outside = place.path().join("notes.md");
        assert_eq!(placed(&shop, &outside.display().to_string()), outside);
    }
}
