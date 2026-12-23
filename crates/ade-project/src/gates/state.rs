use std::collections::hash_map::DefaultHasher;
use std::ffi::OsStr;
use std::fs;
use std::hash::{Hash as _, Hasher as _};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

const PATIENCE: Duration = Duration::from_secs(5);
const RECORD: usize = 3;
const MODULES: &str = ".gitmodules";
const CHANGED: [&str; 4] = ["status", "--porcelain", "-z", "--untracked-files=all"];
const IGNORED: [&str; 6] = [
    "ls-files",
    "-z",
    "--others",
    "--ignored",
    "--exclude-standard",
    "--directory",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilesState(u64);

struct Listed {
    head: Vec<u8>,
    changed: Vec<u8>,
    ignored: Vec<u8>,
}

impl FilesState {
    pub async fn of(folder: &Path) -> Option<Self> {
        let root = git(folder, &["rev-parse", "--show-toplevel"]).await?;
        let root = PathBuf::from(OsStr::from_bytes(root.trim_ascii_end()));
        let (head, changed, ignored) = tokio::join!(
            git(&root, &["rev-parse", "HEAD"]),
            git(&root, &CHANGED),
            git(&root, &IGNORED),
        );
        let listed = Listed {
            head: head.unwrap_or_default(),
            changed: changed?,
            ignored: ignored?,
        };
        let folder = folder.to_path_buf();
        tokio::task::spawn_blocking(move || {
            let has_modules = |place: &Path| fs::symlink_metadata(place.join(MODULES)).is_ok();
            if has_modules(&root) || has_modules(&folder) {
                return None;
            }
            Self::from_lists(&root, &listed)
        })
        .await
        .ok()?
    }

    fn from_lists(root: &Path, listed: &Listed) -> Option<Self> {
        let mut state = DefaultHasher::new();
        listed.head.hash(&mut state);
        for record in listed.changed.split(|byte| *byte == 0) {
            record.hash(&mut state);
            let Some(path) = record.get(RECORD..) else {
                continue;
            };
            let about = fs::symlink_metadata(root.join(OsStr::from_bytes(path)));
            if path.ends_with(b"/") || about.as_ref().is_ok_and(fs::Metadata::is_dir) {
                return None;
            }
            if let Ok(about) = about {
                about.len().hash(&mut state);
                about.modified().ok().hash(&mut state);
            }
        }
        let ignored = listed.ignored.split(|byte| *byte == 0);
        for path in ignored.filter(|path| !path.is_empty()) {
            path.hash(&mut state);
            if let Ok(about) = fs::symlink_metadata(root.join(OsStr::from_bytes(path))) {
                (!about.is_dir()).then_some(about.len()).hash(&mut state);
                about.modified().ok().hash(&mut state);
            }
        }
        Some(Self(state.finish()))
    }
}

async fn git(folder: &Path, arguments: &[&str]) -> Option<Vec<u8>> {
    let asked = Command::new("git")
        .arg("--no-optional-locks")
        .args(arguments)
        .current_dir(folder)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(PATIENCE, asked).await.ok()?.ok()?;
    output.status.success().then_some(output.stdout)
}
