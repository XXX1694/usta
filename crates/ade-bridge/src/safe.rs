use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static STAGED: AtomicU64 = AtomicU64::new(0);

pub(crate) fn leads_outside(root: &Path, path: &Path) -> bool {
    let (Ok(home), Ok(inside)) = (root.canonicalize(), path.strip_prefix(root)) else {
        return true;
    };
    let mut walked = home.clone();
    for part in inside.components() {
        walked.push(part);
        match fs::symlink_metadata(&walked) {
            Err(_) => return false,
            Ok(meta) if !meta.file_type().is_symlink() => {}
            Ok(_) => match walked.canonicalize() {
                Ok(target) if target.starts_with(&home) => walked = target,
                _ => return true,
            },
        }
    }
    false
}

pub(crate) fn replace(path: &Path, text: &str) -> io::Result<()> {
    replace_as(path, text.as_bytes(), None)
}

pub(crate) fn replace_as(path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
    let staged = staged_beside(path);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    restrict(&mut options, mode);
    let written = options
        .open(&staged)
        .and_then(|mut file| file.write_all(bytes))
        .and_then(|()| fs::rename(&staged, path));
    if written.is_err() {
        let _ = fs::remove_file(&staged);
    }
    written
}

#[cfg(unix)]
fn restrict(options: &mut OpenOptions, mode: Option<u32>) {
    use std::os::unix::fs::OpenOptionsExt;

    if let Some(mode) = mode {
        options.mode(mode);
    }
}

#[cfg(not(unix))]
fn restrict(_: &mut OpenOptions, _: Option<u32>) {}

#[cfg(unix)]
pub(crate) fn private_folder(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::create_dir_all(folder)?;
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
pub(crate) fn private_folder(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)
}

fn staged_beside(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let moment = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let turn = STAGED.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(
        ".{name}.usta-{}-{moment}-{turn}",
        std::process::id()
    ))
}
