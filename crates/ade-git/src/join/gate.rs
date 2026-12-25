use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::ErrorKind;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use super::back::lets_go;
use crate::error::GitError;
use crate::foresight::{as_lines, changed, written};
use crate::quiet::{OWN, RUNS};
use crate::repo;
use crate::run::Git;
use crate::snag::{hooks_folder, is_runnable};
use crate::undo::Before;

const SCRIPT: &str = include_str!("gate.sh");
const RUNNERS: &str = "usta-gates";
const OF_USTA: [&str; 2] = ["reference-transaction", "post-index-change"];
const HOOKS: &str = "usta/hooks";
const STATE: &str = "usta/gate";
const MARK: &str = "mark";
const CAME: &str = "came";
const REFUSED: &str = "refused";

static DRAFTS: AtomicU32 = AtomicU32::new(0);

pub(super) struct Gate {
    hooks: PathBuf,
    state: PathBuf,
    theirs: PathBuf,
    lock: PathBuf,
}

impl Gate {
    pub(super) fn before(root: &Path, before: &Before) -> Result<Self, GitError> {
        let folder = repo::git_dir(&repo::open(root)?)?;
        let gate = Self {
            hooks: folder.join(HOOKS),
            state: folder.join(STATE),
            theirs: hooks_folder(root)?,
            lock: folder.join("index.lock"),
        };
        gate.lets_go();
        gate.stands()?;
        gate.knows(root, before)?;
        fs::write(gate.state.join(MARK), "held by Usta\n")?;
        Ok(gate)
    }

    pub(super) fn leads<'a>(&self, git: Git<'a>) -> Result<Git<'a>, GitError> {
        Ok(git
            .with("USTA_HOOKS", repo::utf8(&self.theirs)?)
            .with("USTA_GATE", repo::utf8(&self.state)?)
            .with("USTA_LOCK", repo::utf8(&self.lock)?)
            .set("core.hooksPath", repo::utf8(&self.hooks)?))
    }

    pub(super) fn came(&self) -> PathBuf {
        self.state.join(CAME)
    }

    pub(super) fn has_refused(&self) -> bool {
        self.state.join(REFUSED).exists()
    }

    fn lets_go(&self) {
        lets_go(&self.lock, &self.state.join(MARK));
    }

    fn knows(&self, root: &Path, before: &Before) -> Result<(), GitError> {
        fs::create_dir_all(&self.state)?;
        let comes = before.foretold().unwrap_or(before.head());
        let git = Git::at(root);
        let new = changed(&git, "A", before.head(), comes)?;
        let written = written(&git, before.head(), comes)?;
        fs::write(self.state.join("new"), as_lines(new))?;
        fs::write(self.state.join("written"), as_lines(written))?;
        fs::write(self.state.join("brought"), as_lines(before.brought()))?;
        fs::write(self.state.join("head"), format!("{}\n", before.head()))?;
        fs::write(self.state.join("theirs"), format!("{}\n", before.theirs()))?;
        gone(fs::remove_file(self.came()))?;
        gone(fs::remove_file(self.state.join(RUNS)))?;
        gone(fs::remove_file(self.state.join(OWN)))?;
        gone(fs::remove_file(self.state.join(REFUSED)))
    }

    fn stands(&self) -> Result<(), GitError> {
        fs::create_dir_all(&self.hooks)?;
        let runner = known_to_macos(&std::env::temp_dir().join(RUNNERS))?;
        let mut wanted = self.hooks_of_the_project();
        wanted.extend(OF_USTA.map(OsString::from));
        for entry in fs::read_dir(&self.hooks)? {
            let name = entry?.file_name();
            let link = self.hooks.join(&name);
            let is_right = fs::read_link(&link).is_ok_and(|to| to == runner);
            if !(wanted.contains(&name) && is_right) {
                gone(fs::remove_file(link))?;
                continue;
            }
            wanted.remove(&name);
        }
        for name in wanted {
            symlink(&runner, self.hooks.join(name))?;
        }
        Ok(())
    }

    fn hooks_of_the_project(&self) -> HashSet<OsString> {
        let entries = fs::read_dir(&self.theirs).into_iter().flatten();
        entries
            .flatten()
            .filter(|entry| is_runnable(&entry.path()))
            .map(|entry| entry.file_name())
            .filter(|name| !name.to_string_lossy().contains('.'))
            .collect()
    }
}

impl Drop for Gate {
    fn drop(&mut self) {
        self.lets_go();
    }
}

fn known_to_macos(folder: &Path) -> Result<PathBuf, GitError> {
    let mut hasher = DefaultHasher::new();
    SCRIPT.hash(&mut hasher);
    let runner = folder.join(format!("{:016x}", hasher.finish()));
    if fs::read_to_string(&runner).is_ok_and(|text| text == SCRIPT) {
        return Ok(runner);
    }
    fs::create_dir_all(folder)?;
    let draft = DRAFTS.fetch_add(1, Ordering::Relaxed);
    let draft = folder.join(format!("draft-{}-{draft}", std::process::id()));
    fs::write(&draft, SCRIPT)?;
    fs::set_permissions(&draft, fs::Permissions::from_mode(0o755))?;
    fs::rename(&draft, &runner)?;
    Ok(runner)
}

fn gone(removed: std::io::Result<()>) -> Result<(), GitError> {
    match removed {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;
    use std::thread;

    use super::*;

    const AT_ONCE: usize = 8;
    const FRESH_MACS: usize = 50;

    #[test]
    fn merges_that_begin_at_once_all_get_a_whole_gate() {
        for _ in 0..FRESH_MACS {
            let fresh = tempfile::tempdir().unwrap();
            let begin = Barrier::new(AT_ONCE);
            let stands = || {
                begin.wait();
                let runner = known_to_macos(fresh.path())?;
                Ok::<String, GitError>(fs::read_to_string(runner)?)
            };
            thread::scope(|scope| {
                let gates = [(); AT_ONCE].map(|()| scope.spawn(stands));
                for gate in gates {
                    assert_eq!(gate.join().unwrap().unwrap(), SCRIPT);
                }
            });
        }
    }
}
