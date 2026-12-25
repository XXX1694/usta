use std::path::Path;

use crate::fault::Fault;

#[cfg(target_os = "macos")]
pub(crate) fn came_from_the_internet(file: &Path) -> Result<(), Fault> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt as _;
    use std::time::{SystemTime, UNIX_EPOCH};

    const DOWNLOADED: &str = "0081";
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let since = since.unwrap_or_default().as_secs();
    let note = format!("{DOWNLOADED};{since:x};Usta;");
    let refused = Fault::Tool { tool: "quarantine" };
    let path = CString::new(file.as_os_str().as_bytes()).map_err(|_| refused.clone())?;
    let written = unsafe {
        libc::setxattr(
            path.as_ptr(),
            c"com.apple.quarantine".as_ptr(),
            note.as_ptr().cast(),
            note.len(),
            0,
            0,
        )
    };
    match written {
        0 => Ok(()),
        _ => Err(refused),
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn came_from_the_internet(_: &Path) -> Result<(), Fault> {
    Ok(())
}
