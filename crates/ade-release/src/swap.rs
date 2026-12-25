use std::ffi::CString;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

const ASIDE: &str = "aside";

pub(crate) fn exchange(one: &Path, other: &Path) -> io::Result<()> {
    match at_once(one, other) {
        Err(error) if is_unknown_here(&error) => one_by_one(one, other),
        done => done,
    }
}

fn is_unknown_here(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(libc::ENOTSUP | libc::EINVAL | libc::ENOSYS)
    )
}

#[cfg(target_os = "macos")]
fn at_once(one: &Path, other: &Path) -> io::Result<()> {
    let named = |path: &Path| CString::new(path.as_os_str().as_bytes()).map_err(io::Error::other);
    let (one, other) = (named(one)?, named(other)?);
    match unsafe { libc::renamex_np(one.as_ptr(), other.as_ptr(), libc::RENAME_SWAP) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

#[cfg(not(target_os = "macos"))]
fn at_once(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::from_raw_os_error(libc::ENOSYS))
}

fn one_by_one(one: &Path, other: &Path) -> io::Result<()> {
    let aside = one.with_extension(ASIDE);
    fs::rename(other, &aside)?;
    if let Err(error) = fs::rename(one, other) {
        fs::rename(&aside, other)?;
        return Err(error);
    }
    fs::rename(&aside, one)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_folders_take_the_place_of_each_other() {
        for way in [exchange, one_by_one] {
            let folder = tempfile::tempdir().unwrap();
            let (one, other) = (folder.path().join(".one"), folder.path().join("Other.app"));
            for (at, words) in [(&one, "new"), (&other, "old")] {
                fs::create_dir(at).unwrap();
                fs::write(at.join("words"), words).unwrap();
            }
            way(&one, &other).unwrap();
            let read = |at: &Path| fs::read_to_string(at.join("words")).unwrap();
            assert_eq!((read(&one), read(&other)), ("old".into(), "new".into()));
            assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
            assert!(way(&folder.path().join("nobody"), &other).is_err());
            assert_eq!(read(&other), "new", "what stands stays");
        }
    }
}
