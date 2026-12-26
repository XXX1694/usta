#[cfg(target_os = "macos")]
use std::ffi::CString;
use std::fs::{self, Metadata, Permissions};
use std::io::{self, ErrorKind};
#[cfg(target_os = "macos")]
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Component, Path};

pub(super) fn is_blocked(slot: &Path, path: &Path) -> bool {
    let mut above = path.ancestors().skip(1);
    above.any(|folder| fs::symlink_metadata(slot.join(folder)).is_ok_and(|found| !found.is_dir()))
}

pub(super) fn write(source: &Path, meta: &Metadata, draft: &Path) -> io::Result<()> {
    if meta.is_symlink() {
        return symlink(fs::read_link(source)?, draft);
    }
    if !meta.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    fs::copy(source, draft)?;
    unlock(draft)?;
    fs::set_permissions(draft, Permissions::from_mode(meta.permissions().mode()))
}

#[cfg(target_os = "macos")]
fn unlock(file: &Path) -> io::Result<()> {
    use std::os::macos::fs::MetadataExt as _;

    let flags = fs::symlink_metadata(file)?.st_flags();
    let open = flags & !(libc::UF_IMMUTABLE | libc::UF_APPEND);
    if open == flags {
        return Ok(());
    }
    let path = CString::new(file.as_os_str().as_bytes())?;
    match unsafe { libc::chflags(path.as_ptr(), open) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

#[cfg(not(target_os = "macos"))]
fn unlock(_: &Path) -> io::Result<()> {
    Ok(())
}

pub(super) fn clears_drafts(drafts: &Path) {
    for left in fs::read_dir(drafts).into_iter().flatten().flatten() {
        let _ = unlock(&left.path());
        let _ = fs::remove_file(left.path());
    }
    let _ = fs::remove_dir(drafts);
}

pub(super) fn follows_the_rights(meta: &Metadata, target: &Path) -> io::Result<()> {
    let here = fs::symlink_metadata(target)?;
    let is_the_same = here.permissions().mode() == meta.permissions().mode();
    if meta.is_symlink() || is_the_same {
        return Ok(());
    }
    let rights = Permissions::from_mode(meta.permissions().mode());
    fs::set_permissions(target, rights)
}

pub(super) fn put_where_nothing_is(draft: &Path, meta: &Metadata, target: &Path) -> io::Result<()> {
    match meta.is_symlink() {
        true => symlink(fs::read_link(draft)?, target),
        false => fs::hard_link(draft, target),
    }
}

pub(crate) fn leads_out(project: &Path, link: &Path) -> bool {
    let Ok(leads) = fs::read_link(link) else {
        return true;
    };
    if leads.is_absolute() {
        return true;
    }
    let above = link.parent().unwrap_or(project);
    if let Ok(real) = above.join(&leads).canonicalize() {
        return !real.starts_with(project);
    }
    let mut depth = above
        .strip_prefix(project)
        .map_or(0, |inside| inside.components().count());
    for part in leads.components() {
        match part {
            Component::ParentDir if depth == 0 => return true,
            Component::ParentDir => depth -= 1,
            Component::Normal(_) => depth += 1,
            _ => {}
        }
    }
    false
}

pub(crate) fn leave_no_empty_folder(slot: &Path, file: &Path) {
    let above = file.ancestors().skip(1);
    for folder in above.filter(|folder| !folder.as_os_str().is_empty()) {
        if fs::remove_dir(slot.join(folder)).is_err() {
            return;
        }
    }
}
