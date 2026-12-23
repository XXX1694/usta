use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash as _, Hasher as _};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

const PATIENCE: Duration = Duration::from_secs(5);
const RECORD: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilesState(u64);

impl FilesState {
    pub async fn of(folder: &Path) -> Option<Self> {
        let head = git(folder, &["rev-parse", "HEAD"])
            .await
            .unwrap_or_default();
        let status = ["status", "--porcelain", "-z", "--untracked-files=all"];
        let listed = git(folder, &status).await?;
        let root = git(folder, &["rev-parse", "--show-toplevel"]).await?;
        let root = Path::new(std::ffi::OsStr::from_bytes(root.trim_ascii_end())).to_path_buf();
        tokio::task::spawn_blocking(move || {
            let mut state = DefaultHasher::new();
            head.hash(&mut state);
            for record in listed.split(|byte| *byte == 0) {
                record.hash(&mut state);
                let Some(path) = record.get(RECORD..) else {
                    continue;
                };
                let file = root.join(std::ffi::OsStr::from_bytes(path));
                if let Ok(about) = fs::symlink_metadata(file) {
                    about.len().hash(&mut state);
                    about.modified().ok().hash(&mut state);
                }
            }
            Self(state.finish())
        })
        .await
        .ok()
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
