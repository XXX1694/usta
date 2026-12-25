#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_int, c_void};
    use std::fs::File;
    use std::io;
    use std::mem::MaybeUninit;
    use std::os::fd::AsRawFd as _;
    use std::os::unix::ffi::OsStrExt as _;
    use std::path::Path;
    use std::ptr;
    use std::time::{SystemTime, UNIX_EPOCH};

    const EXTENDED_RULES: c_int = 0x100;
    const MADE_BY: &CStr = c"com.apple.provenance";

    unsafe extern "C" {
        fn acl_init(count: c_int) -> *mut c_void;
        fn acl_set_file(path: *const libc::c_char, kind: c_int, rules: *mut c_void) -> c_int;
        fn acl_free(rules: *mut c_void) -> c_int;
    }

    pub(crate) fn may_leave_its_folder(path: &Path) -> bool {
        const MAY_DELETE: c_int = 1 << 12;
        spelled(path).is_ok_and(|path| unsafe { libc::access(path.as_ptr(), MAY_DELETE) } == 0)
    }

    pub(crate) fn exchange(one: &Path, other: &Path) -> io::Result<()> {
        rename(one, other, libc::RENAME_SWAP, libc::VOL_CAP_INT_RENAME_SWAP)
    }

    pub(crate) fn settle(from: &Path, to: &Path) -> io::Result<()> {
        rename(from, to, libc::RENAME_EXCL, libc::VOL_CAP_INT_RENAME_EXCL)
    }

    fn rename(from: &Path, to: &Path, how: libc::c_uint, needs: u32) -> io::Result<()> {
        let (from, to) = (spelled(from)?, spelled(to)?);
        if abilities(&from)? & needs == 0 {
            return Err(io::ErrorKind::Unsupported.into());
        }
        done(unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), how) })
    }

    #[repr(C, packed(4))]
    struct Told {
        length: u32,
        abilities: libc::vol_capabilities_attr_t,
    }

    fn abilities(path: &CStr) -> io::Result<u32> {
        let mut disk = MaybeUninit::<libc::statfs>::uninit();
        done(unsafe { libc::statfs(path.as_ptr(), disk.as_mut_ptr()) })?;
        let mut which = asked_for(0, libc::ATTR_VOL_INFO | libc::ATTR_VOL_CAPABILITIES);
        let mut told = MaybeUninit::<Told>::zeroed();
        done(unsafe {
            libc::getattrlist(
                (*disk.as_ptr()).f_mntonname.as_ptr(),
                (&raw mut which).cast(),
                told.as_mut_ptr().cast(),
                size_of::<Told>(),
                0,
            )
        })?;
        let told = unsafe { told.assume_init() }.abilities;
        let kind = libc::VOL_CAPABILITIES_INTERFACES;
        Ok(told.capabilities[kind] & told.valid[kind])
    }

    fn asked_for(common: u32, of_the_disk: u32) -> libc::attrlist {
        libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: common,
            volattr: of_the_disk,
            dirattr: 0,
            fileattr: 0,
            forkattr: 0,
        }
    }

    pub(crate) fn dress(like: &File, fresh: &File) -> io::Result<()> {
        let all = libc::COPYFILE_ACL | libc::COPYFILE_STAT | libc::COPYFILE_XATTR;
        let (from, to) = (like.as_raw_fd(), fresh.as_raw_fd());
        done(unsafe { libc::fcopyfile(from, to, ptr::null_mut(), all) })?;
        let wanted = notes(like)?;
        let worn = notes(fresh)?;
        for note in wanted.iter().filter(|note| !worn.contains(note)) {
            write_note(fresh, note)?;
        }
        let worn = notes(fresh)?;
        match wanted.iter().all(|note| worn.contains(note)) {
            true => Ok(()),
            false => Err(io::ErrorKind::Unsupported.into()),
        }
    }

    type Note = (CString, Vec<u8>);

    fn notes(file: &File) -> io::Result<Vec<Note>> {
        let from = file.as_raw_fd();
        let names = filled(|to, size| unsafe { libc::flistxattr(from, to.cast(), size, 0) })?;
        names
            .split(|byte| *byte == 0)
            .filter(|name| !name.is_empty() && *name != MADE_BY.to_bytes())
            .map(|name| {
                let name = CString::new(name).map_err(io::Error::other)?;
                let value = filled(|to, size| unsafe {
                    libc::fgetxattr(from, name.as_ptr(), to.cast(), size, 0, 0)
                })?;
                Ok((name, value))
            })
            .collect()
    }

    fn write_note(file: &File, (name, value): &Note) -> io::Result<()> {
        let (to, from) = (file.as_raw_fd(), value.as_ptr().cast());
        done(unsafe { libc::fsetxattr(to, name.as_ptr(), from, value.len(), 0, 0) })
    }

    fn filled(ask: impl Fn(*mut u8, usize) -> libc::ssize_t) -> io::Result<Vec<u8>> {
        let told =
            |told: libc::ssize_t| usize::try_from(told).map_err(|_| io::Error::last_os_error());
        let mut found = vec![0; told(ask(ptr::null_mut(), 0))?];
        let size = told(ask(found.as_mut_ptr(), found.len()))?;
        found.truncate(size);
        Ok(found)
    }

    pub(crate) fn born(file: &File, at: SystemTime) -> io::Result<()> {
        let since = at.duration_since(UNIX_EPOCH).unwrap_or_default();
        let mut time = libc::timespec {
            tv_sec: libc::time_t::try_from(since.as_secs()).unwrap_or(0),
            tv_nsec: since.subsec_nanos().into(),
        };
        let mut which = asked_for(libc::ATTR_CMN_CRTIME, 0);
        done(unsafe {
            libc::fsetattrlist(
                file.as_raw_fd(),
                (&raw mut which).cast(),
                (&raw mut time).cast(),
                size_of::<libc::timespec>(),
                0,
            )
        })
    }

    pub(crate) fn forget_rules(path: &Path) -> io::Result<()> {
        let path = spelled(path)?;
        unsafe {
            let none = acl_init(0);
            if none.is_null() {
                return Err(io::Error::last_os_error());
            }
            let set = done(acl_set_file(path.as_ptr(), EXTENDED_RULES, none));
            acl_free(none);
            set
        }
    }

    fn spelled(path: &Path) -> io::Result<CString> {
        CString::new(path.as_os_str().as_bytes()).map_err(io::Error::other)
    }

    fn done(told: c_int) -> io::Result<()> {
        match told {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod elsewhere {
    use std::fs::{self, File};
    use std::io::{self, ErrorKind};
    use std::path::Path;
    use std::time::SystemTime;

    pub(crate) fn may_leave_its_folder(_path: &Path) -> bool {
        false
    }

    pub(crate) fn exchange(_one: &Path, _other: &Path) -> io::Result<()> {
        Err(ErrorKind::Unsupported.into())
    }

    pub(crate) fn settle(from: &Path, to: &Path) -> io::Result<()> {
        if from.is_dir() {
            return Err(ErrorKind::Unsupported.into());
        }
        fs::hard_link(from, to)?;
        fs::remove_file(from)
    }

    pub(crate) fn dress(_like: &File, _fresh: &File) -> io::Result<()> {
        Err(ErrorKind::Unsupported.into())
    }

    pub(crate) fn born(_file: &File, _at: SystemTime) -> io::Result<()> {
        Err(ErrorKind::Unsupported.into())
    }

    pub(crate) fn forget_rules(_path: &Path) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(target_os = "macos")]
pub(crate) use mac::{born, dress, exchange, forget_rules, may_leave_its_folder, settle};

#[cfg(not(target_os = "macos"))]
pub(crate) use elsewhere::{born, dress, exchange, forget_rules, may_leave_its_folder, settle};
