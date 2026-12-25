use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

use ade_core::disk;

pub(crate) fn own_folder(folder: &Path) -> io::Result<()> {
    disk::create_own_folder(folder)?;
    let known = fs::symlink_metadata(folder)?;
    if !known.is_dir() || !is_ours(&known) {
        let told = format!("{} is not a folder of its own", folder.display());
        return Err(io::Error::new(ErrorKind::PermissionDenied, told));
    }
    disk::close_folder(folder)
}

fn is_ours(known: &Metadata) -> bool {
    known.uid() == unsafe { libc::geteuid() }
}

pub(crate) fn own_file(file: &Path) -> io::Result<File> {
    let open = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(file)?;
    let known = open.metadata()?;
    if !known.is_file() || !is_ours(&known) || known.nlink() > 1 {
        let told = format!("{} is not a file of its own", file.display());
        return Err(io::Error::new(ErrorKind::PermissionDenied, told));
    }
    Ok(open)
}

pub(crate) type Mark = (u64, u64);

pub(crate) fn mark(known: &Metadata) -> Mark {
    (known.dev(), known.ino())
}

pub(crate) fn mark_of(path: &Path) -> Option<Mark> {
    fs::symlink_metadata(path).ok().as_ref().map(mark)
}
