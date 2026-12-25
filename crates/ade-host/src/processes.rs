use std::collections::BTreeSet;

const DEEPEST: usize = 128;

pub(crate) fn number(process: u32) -> Option<libc::pid_t> {
    libc::pid_t::try_from(process)
        .ok()
        .filter(|process| *process > 1)
}

pub(crate) fn session_of(process: u32) -> Option<u32> {
    let leader = unsafe { libc::getsid(number(process)?) };
    u32::try_from(leader).ok().filter(|leader| *leader > 0)
}

pub(crate) fn descends_from(process: u32, ancestor: u32) -> bool {
    let mut at = process;
    for _ in 0..DEEPEST {
        if at == ancestor {
            return true;
        }
        match parent_of(at).filter(|parent| *parent > 1) {
            Some(parent) => at = parent,
            None => return false,
        }
    }
    true
}

fn is_in(process: u32, sessions: &BTreeSet<u32>) -> bool {
    session_of(process).is_some_and(|leader| sessions.contains(&leader))
}

pub(crate) fn is_anybody_in(sessions: &BTreeSet<u32>) -> bool {
    all().into_iter().any(|process| is_in(process, sessions))
}

pub(crate) fn groups_in(sessions: &BTreeSet<u32>) -> BTreeSet<libc::pid_t> {
    let mut groups = BTreeSet::new();
    for process in all() {
        if is_in(process, sessions)
            && let Some(process) = number(process)
        {
            let group = unsafe { libc::getpgid(process) };
            groups.extend((group > 1).then_some(group));
        }
    }
    groups
}

pub(crate) fn children_of(process: u32) -> BTreeSet<u32> {
    let is_child = |other: &u32| parent_of(*other) == Some(process);
    all().into_iter().filter(is_child).collect()
}

#[cfg(target_os = "macos")]
mod asked {
    use std::mem::{MaybeUninit, size_of};

    const ROOM: usize = 256;

    fn known(process: u32) -> Option<libc::proc_bsdinfo> {
        let process = libc::c_int::try_from(process).ok()?;
        let size = libc::c_int::try_from(size_of::<libc::proc_bsdinfo>()).ok()?;
        let mut known = MaybeUninit::<libc::proc_bsdinfo>::zeroed();
        let kind = libc::PROC_PIDTBSDINFO;
        let into = known.as_mut_ptr().cast();
        let read = unsafe { libc::proc_pidinfo(process, kind, 0, into, size) };
        (read == size).then(|| unsafe { known.assume_init() })
    }

    pub(crate) fn parent_of(process: u32) -> Option<u32> {
        known(process).map(|known| known.pbi_ppid)
    }

    pub(crate) fn all() -> Vec<u32> {
        let many = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
        let room = usize::try_from(many).unwrap_or(0) + ROOM;
        let mut found = vec![0_u32; room];
        let bytes = libc::c_int::try_from(room * size_of::<u32>()).unwrap_or(0);
        let count = unsafe { libc::proc_listallpids(found.as_mut_ptr().cast(), bytes) };
        found.truncate(usize::try_from(count).unwrap_or(0));
        found.retain(|process| *process > 1);
        found
    }

    pub(crate) fn program_of(process: u32) -> Option<String> {
        const LONGEST: usize = 4 * 1024;
        let mut path = vec![0_u8; LONGEST];
        let room = u32::try_from(path.len()).ok()?;
        let process = libc::c_int::try_from(process).ok()?;
        let length = unsafe { libc::proc_pidpath(process, path.as_mut_ptr().cast(), room) };
        path.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
        String::from_utf8(path).ok()
    }
}

#[cfg(not(target_os = "macos"))]
mod asked {
    use std::fs;

    pub(crate) fn parent_of(process: u32) -> Option<u32> {
        let told = fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
        let after = told.rsplit_once(')')?.1;
        after.split_whitespace().nth(1)?.parse().ok()
    }

    pub(crate) fn all() -> Vec<u32> {
        let entries = fs::read_dir("/proc").into_iter().flatten().flatten();
        entries
            .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
            .collect()
    }

    pub(crate) fn program_of(process: u32) -> Option<String> {
        let program = fs::read_link(format!("/proc/{process}/exe")).ok()?;
        program.into_os_string().into_string().ok()
    }
}

pub(crate) use asked::program_of;
use asked::{all, parent_of};

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    #[test]
    fn a_child_is_found_from_both_sides() {
        let own = std::process::id();
        let mut child = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        assert!(descends_from(child.id(), own));
        assert!(!descends_from(own, child.id()));
        assert!(children_of(own).contains(&child.id()));
        assert_eq!(session_of(child.id()), session_of(own));
        assert!(program_of(child.id()).unwrap().ends_with("sleep"));
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(
            !descends_from(child.id(), own),
            "who is gone descends from nobody"
        );
    }
}
