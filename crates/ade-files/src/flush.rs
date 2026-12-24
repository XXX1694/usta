use std::fs::File;
use std::io::{self, Write as _};
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

const ONLY_MINE: u32 = 0o600;

pub(crate) fn onto_the_disk(file: &File) -> io::Result<()> {
    match file.sync_all() {
        Err(error) if is_not_for_this_disk(&error) => to_the_disk(file),
        synced => synced,
    }
}

pub(crate) fn to_the_disk(file: &File) -> io::Result<()> {
    match unsafe { libc::fsync(file.as_raw_fd()) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

fn is_not_for_this_disk(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::ENOTSUP | libc::ENOTTY | libc::EINVAL)
    )
}

pub(crate) fn folder_of(path: &Path) {
    if let Some(folder) = path.parent().and_then(|folder| File::open(folder).ok()) {
        to_the_disk(&folder).ok();
    }
}

pub(crate) fn new_file(path: &Path, bytes: &[u8]) -> io::Result<File> {
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(ONLY_MINE)
        .open(path)?;
    file.write_all(bytes)?;
    to_the_disk(&file)?;
    Ok(file)
}
