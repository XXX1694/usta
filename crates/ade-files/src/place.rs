use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

const MOST_LINKS: usize = 32;

pub(crate) fn end_of_links(path: &Path) -> io::Result<PathBuf> {
    let mut path = path.to_owned();
    for _ in 0..MOST_LINKS {
        match fs::read_link(&path) {
            Ok(next) => path = path.parent().unwrap_or(Path::new("/")).join(next),
            Err(_) => return Ok(path),
        }
    }
    Err(io::Error::from_raw_os_error(libc::ELOOP))
}

pub(crate) fn real(path: &Path) -> io::Result<PathBuf> {
    let path = end_of_links(path)?;
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(ErrorKind::InvalidInput.into());
    };
    let folder = match folder.as_os_str().is_empty() {
        true => Path::new("."),
        false => folder,
    };
    Ok(fs::canonicalize(folder)?.join(name))
}

pub(crate) fn name_for_the_shelf(path: &Path) -> PathBuf {
    real(path).unwrap_or_else(|_| path.to_owned())
}
