use std::ffi::{CStr, CString, OsStr, c_char, c_int, c_void};
use std::mem::{MaybeUninit, size_of};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

const GIT: &[u8] = b"git";
const HELPER: &[u8] = b"git-";
const LONGEST_NAME: usize = 64;
const SPARE: usize = 64;
const MOST_IN_A_GROUP: usize = 4096;
const EVERY_PROCESS: u32 = 1;

unsafe extern "C" {
    fn proc_listpidspath(
        kind: u32,
        of: u32,
        path: *const c_char,
        flags: u32,
        found: *mut c_void,
        room: c_int,
    ) -> c_int;
}

pub(crate) fn have_open(file: &Path) -> bool {
    let Ok(path) = CString::new(file.as_os_str().as_bytes()) else {
        return true;
    };
    let mut found = [0_i32; SPARE];
    let room = i32::try_from(size_of_val(&found)).unwrap_or_default();
    let filled = unsafe {
        proc_listpidspath(
            EVERY_PROCESS,
            0,
            path.as_ptr(),
            0,
            found.as_mut_ptr().cast(),
            room,
        )
    };
    filled != 0
}

pub(crate) fn all() -> Option<Vec<i32>> {
    let known = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    let room = usize::try_from(known).ok()? + SPARE;
    let mut found = vec![0_i32; room];
    let bytes = i32::try_from(room * size_of::<i32>()).ok()?;
    let count = unsafe { libc::proc_listallpids(found.as_mut_ptr().cast(), bytes) };
    found.truncate(usize::try_from(count).ok().filter(|count| *count > 0)?);
    Some(found)
}

pub(crate) fn is_git(process: i32) -> bool {
    let name = name_of(process);
    name == GIT || name.starts_with(HELPER)
}

fn lives(process: i32) -> bool {
    !name_of(process).is_empty()
}

fn name_of(process: i32) -> Vec<u8> {
    let mut name = vec![0_u8; LONGEST_NAME];
    let room = u32::try_from(LONGEST_NAME).unwrap_or_default();
    let length = unsafe { libc::proc_name(process, name.as_mut_ptr().cast(), room) };
    name.truncate(usize::try_from(length).unwrap_or_default());
    name
}

pub(crate) fn folder_of(process: i32) -> Option<PathBuf> {
    let mut found = MaybeUninit::<libc::proc_vnodepathinfo>::zeroed();
    let size = i32::try_from(size_of::<libc::proc_vnodepathinfo>()).ok()?;
    let filled = unsafe {
        libc::proc_pidinfo(
            process,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            found.as_mut_ptr().cast(),
            size,
        )
    };
    if filled != size {
        return None;
    }
    let found = unsafe { found.assume_init() };
    let path = found.pvi_cdir.vip_path.as_ptr().cast();
    let path = unsafe { CStr::from_ptr(path) };
    Some(PathBuf::from(OsStr::from_bytes(path.to_bytes())))
}

pub(crate) fn stand_in(folder: &Path) -> bool {
    let all = all().unwrap_or_default();
    let others = all.into_iter().filter(|process| !is_git(*process));
    let mut folders = others.filter_map(folder_of);
    folders.any(|place| place.starts_with(folder))
}

pub(crate) fn of_group(leader: u32) -> Vec<i32> {
    let Ok(leader) = i32::try_from(leader) else {
        return Vec::new();
    };
    let mut found = vec![0_i32; MOST_IN_A_GROUP];
    let room = i32::try_from(MOST_IN_A_GROUP * size_of::<i32>()).unwrap_or_default();
    let count = unsafe { libc::proc_listpgrppids(leader, found.as_mut_ptr().cast(), room) };
    found.truncate(usize::try_from(count).unwrap_or_default());
    found.retain(|process| *process != 0 && *process != leader && lives(*process));
    found
}
