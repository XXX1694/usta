use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

use ade_core::disk::is_ours;
pub(crate) use ade_core::disk::{Mark, mark, mark_of, own_folder};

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
