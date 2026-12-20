use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use ade_core::SessionId;

const KEPT_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub(super) fn sweep(captures: &Path, current: SessionId, now: SystemTime) {
    let Ok(entries) = fs::read_dir(captures) else {
        return;
    };
    let Some(cutoff) = now.checked_sub(KEPT_FOR) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let Some(session) = owner(&path) else {
            continue;
        };
        if session == current {
            continue;
        }
        if latest_change(&path).is_some_and(|touched| touched < cutoff)
            && let Err(error) = fs::remove_dir_all(&path)
        {
            tracing::warn!(path = %path.display(), %error, "old captures not removed");
        }
    }
}

fn owner(path: &Path) -> Option<SessionId> {
    let kind = fs::symlink_metadata(path).ok()?;
    if !kind.is_dir() {
        return None;
    }
    path.file_name()?.to_str()?.parse().ok()
}

fn latest_change(folder: &Path) -> Option<SystemTime> {
    let own = fs::symlink_metadata(folder).ok()?.modified().ok()?;
    let files = fs::read_dir(folder).ok()?;
    Some(
        files
            .filter_map(Result::ok)
            .filter_map(|file| file.metadata().ok()?.modified().ok())
            .fold(own, SystemTime::max),
    )
}
