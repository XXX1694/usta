use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::Path;

const OWN_FOLDER: u32 = 0o700;
const OWN_FILE: u32 = 0o600;
const EVERY_RIGHT: u32 = 0o777;

pub fn create_own_folder(folder: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(OWN_FOLDER)
        .create(folder)
}

pub fn close_folder(folder: &Path) -> io::Result<()> {
    close(folder, OWN_FOLDER, fs::Metadata::is_dir)
}

pub fn create_own_file(file: &Path) -> io::Result<()> {
    let created = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(OWN_FILE)
        .open(file);
    match created {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => close_file(file),
        other => other.map(drop),
    }
}

pub fn own_folder(folder: &Path) -> io::Result<()> {
    create_own_folder(folder)?;
    let known = fs::symlink_metadata(folder)?;
    if !known.is_dir() || !is_ours(&known) {
        let told = format!("{} is not a folder of its own", folder.display());
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, told));
    }
    close_folder(folder)
}

pub fn is_ours(known: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    known.uid() == unsafe { libc::geteuid() }
}

pub type Mark = (u64, u64);

pub fn mark(known: &fs::Metadata) -> Mark {
    use std::os::unix::fs::MetadataExt as _;
    (known.dev(), known.ino())
}

pub fn mark_of(path: &Path) -> Option<Mark> {
    fs::symlink_metadata(path).ok().as_ref().map(mark)
}

pub fn close_file(file: &Path) -> io::Result<()> {
    close(file, OWN_FILE, fs::Metadata::is_file)
}

pub fn close_socket(socket: &Path) -> io::Result<()> {
    use std::os::unix::fs::FileTypeExt as _;
    close(socket, OWN_FILE, |known| known.file_type().is_socket())
}

fn close(path: &Path, mode: u32, is_meant: fn(&fs::Metadata) -> bool) -> io::Result<()> {
    let known = fs::metadata(path)?;
    if !is_meant(&known) || known.permissions().mode() & EVERY_RIGHT == mode {
        return Ok(());
    }
    fs::set_permissions(path, Permissions::from_mode(mode))
}

pub fn free_space(folder: &Path) -> Option<u64> {
    use std::ffi::CString;
    use std::mem::MaybeUninit;
    use std::os::unix::ffi::OsStrExt as _;

    let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut found = MaybeUninit::<libc::statvfs>::uninit();
    let read = unsafe { libc::statvfs(path.as_ptr(), found.as_mut_ptr()) };
    if read != 0 {
        return None;
    }
    let found = unsafe { found.assume_init() };
    #[cfg(target_os = "macos")]
    {
        Some(u64::from(found.f_bavail).saturating_mul(found.f_frsize))
    }
    #[cfg(not(target_os = "macos"))]
    {
        Some(found.f_bavail.saturating_mul(found.f_frsize))
    }
}
