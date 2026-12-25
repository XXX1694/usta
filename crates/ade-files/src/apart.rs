use std::io;
use std::path::Path;

use ade_core::disk::{close_folder, create_own_folder};

pub(crate) fn folder(folder: &Path) -> io::Result<()> {
    if folder.is_dir() {
        return close_folder(folder);
    }
    create_own_folder(folder)?;
    never_backed_up(folder);
    Ok(())
}

#[cfg(target_os = "macos")]
fn never_backed_up(folder: &Path) {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt as _;

    const NAME: &std::ffi::CStr = c"com.apple.metadata:com_apple_backup_excludeItem";
    const VALUE: &[u8] = b"bplist00_\x10\x11com.apple.backupd\x08\0\0\0\0\0\0\x01\x01\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x1c";
    if let Ok(path) = CString::new(folder.as_os_str().as_bytes()) {
        unsafe {
            libc::setxattr(
                path.as_ptr(),
                NAME.as_ptr(),
                VALUE.as_ptr().cast(),
                VALUE.len(),
                0,
                0,
            );
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn never_backed_up(_folder: &Path) {}
