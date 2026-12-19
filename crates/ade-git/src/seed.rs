use std::env;
use std::fs;
use std::path::{Component, Path};

use crate::run::Git;

const SHARED_CACHES: [(&str, &str); 2] =
    [("PUB_CACHE", ".pub-cache"), ("GRADLE_USER_HOME", ".gradle")];

pub fn cache_env(home: &Path) -> Vec<(String, String)> {
    SHARED_CACHES
        .iter()
        .map(|(name, folder)| {
            let value = env::var(name)
                .ok()
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| home.join(folder).to_string_lossy().into_owned());
            ((*name).to_owned(), value)
        })
        .collect()
}

pub(crate) fn seed(main: &Path, slot: &Path, names: &[String]) {
    for name in names {
        seed_directory(main, slot, name);
    }
}

fn seed_directory(main: &Path, slot: &Path, name: &str) -> Option<()> {
    let plain = Path::new(name)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if name.is_empty() || !plain {
        return None;
    }
    let source = main.join(name);
    let target = slot.join(name);
    let parent = target.parent()?;
    let is_directory = fs::symlink_metadata(&source).ok()?.is_dir();
    if !is_directory || fs::symlink_metadata(&target).is_ok() || !parent.is_dir() {
        return None;
    }
    let ignored = Git::at(main)
        .succeeds(&["check-ignore", "--quiet", "--", name])
        .ok()?;
    if !ignored || !clone::supported(&source, parent) {
        return None;
    }
    if !clone::copy(&source, &target) {
        let _ = fs::remove_dir_all(&target);
    }
    Some(())
}

#[cfg(target_os = "macos")]
mod clone {
    use std::path::Path;
    use std::process::{Command, Stdio};

    pub(super) fn supported(source: &Path, target_parent: &Path) -> bool {
        match (volume(source), volume(target_parent)) {
            (Some(from), Some(to)) => from == to && from.1 == "apfs",
            _ => false,
        }
    }

    pub(super) fn copy(source: &Path, target: &Path) -> bool {
        Command::new("/bin/cp")
            .arg("-c")
            .arg("-R")
            .arg(source)
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    fn volume(path: &Path) -> Option<(String, String)> {
        let output = Command::new("/bin/df")
            .arg("-Y")
            .arg(path)
            .stdin(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let table = String::from_utf8_lossy(&output.stdout);
        let mut fields = table.lines().nth(1)?.split_whitespace();
        Some((fields.next()?.to_owned(), fields.next()?.to_owned()))
    }
}

#[cfg(not(target_os = "macos"))]
mod clone {
    use std::path::Path;

    pub(super) fn supported(_source: &Path, _target_parent: &Path) -> bool {
        false
    }

    pub(super) fn copy(_source: &Path, _target: &Path) -> bool {
        false
    }
}
