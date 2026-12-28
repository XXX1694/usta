use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use crate::caller::Stranger;

const DEEPEST: usize = 128;
const HOST: &str = "usta-host";

pub(crate) fn number(process: u32) -> Option<libc::pid_t> {
    libc::pid_t::try_from(process)
        .ok()
        .filter(|process| *process > 1)
}

pub(crate) fn session_of(process: u32) -> Option<u32> {
    let leader = unsafe { libc::getsid(number(process)?) };
    u32::try_from(leader).ok().filter(|leader| *leader > 0)
}

pub(crate) fn comes_from(
    process: u32,
    host: u32,
    terminals: &BTreeSet<u32>,
) -> Result<bool, Stranger> {
    session_of(process).ok_or(Stranger::Gone)?;
    let mut at = process;
    for _ in 0..DEEPEST {
        if at == host || is_in(at, terminals) {
            return Ok(true);
        }
        match parent_of(at).filter(|parent| *parent > 1) {
            Some(parent) => at = parent,
            None => return Ok(false),
        }
    }
    Ok(true)
}

fn is_a_host(program: &Path) -> bool {
    program.file_name().is_some_and(|name| name == HOST)
}

pub fn program_of_the_host(process: u32) -> Option<PathBuf> {
    program_of(process).filter(|program| is_a_host(program))
}

pub(crate) fn is_named_as_a_host(process: u32) -> bool {
    program_of(process).is_some_and(|program| is_a_host(&program))
}

pub(crate) fn is_run_from(process: u32, program: &Path) -> bool {
    let runs = program_of(process);
    if runs.is_some() && runs == fs::canonicalize(program).ok() {
        return true;
    }
    let began_before_it_was_put_there = started_at(process)
        .zip(fs::metadata(program).ok())
        .is_some_and(|(started, program)| started < program.ctime());
    began_before_it_was_put_there && runs.is_none_or(|runs| is_a_host(&runs))
}

pub(crate) fn inhabited(sessions: &BTreeSet<u32>) -> BTreeSet<u32> {
    let leaders = all().into_iter().filter_map(session_of);
    leaders.filter(|leader| sessions.contains(leader)).collect()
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

pub(crate) fn raiser_of(process: u32) -> Option<u32> {
    parent_of(process).filter(|parent| is_named_as_a_host(*parent))
}

pub(crate) fn children_of(process: u32) -> BTreeSet<u32> {
    let is_child = |other: &u32| parent_of(*other) == Some(process);
    all().into_iter().filter(is_child).collect()
}

#[cfg(target_os = "macos")]
mod asked {
    use std::ffi::OsString;
    use std::mem::{MaybeUninit, size_of};
    use std::os::unix::ffi::OsStringExt as _;
    use std::path::PathBuf;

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

    pub(crate) fn started_at(process: u32) -> Option<i64> {
        i64::try_from(known(process)?.pbi_start_tvsec).ok()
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

    pub(crate) fn program_of(process: u32) -> Option<PathBuf> {
        const LONGEST: usize = 4 * 1024;
        let mut path = vec![0_u8; LONGEST];
        let room = u32::try_from(path.len()).ok()?;
        let process = libc::c_int::try_from(process).ok()?;
        let length = unsafe { libc::proc_pidpath(process, path.as_mut_ptr().cast(), room) };
        path.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
        Some(PathBuf::from(OsString::from_vec(path)))
    }
}

#[cfg(not(target_os = "macos"))]
mod asked {
    use std::fs;
    use std::path::PathBuf;

    pub(crate) fn started_at(_: u32) -> Option<i64> {
        None
    }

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

    pub(crate) fn program_of(process: u32) -> Option<PathBuf> {
        fs::read_link(format!("/proc/{process}/exe")).ok()
    }
}

pub(crate) use asked::started_at;
use asked::{all, parent_of, program_of};

#[cfg(test)]
mod tests {
    use std::process::{Child, Command, Stdio};
    use std::thread::sleep;
    use std::time::Duration;

    use super::*;

    const WAITS: &str = "USTA_TEST_WAITS";
    const KEPT: &str = "usta-stand-ins/hosts";

    #[test]
    fn a_child_is_found_from_both_sides() {
        let (own, nobody) = (std::process::id(), BTreeSet::new());
        let mut child = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        let id = child.id();
        assert_eq!(comes_from(id, own, &nobody), Ok(true));
        assert_eq!(comes_from(own, id, &nobody), Ok(false));
        let session = BTreeSet::from([session_of(own).unwrap()]);
        assert_eq!(comes_from(id, 0, &session), Ok(true), "through its session");
        assert!(children_of(own).contains(&id));
        assert!(is_run_from(id, Path::new("/bin/sleep")));
        assert!(
            !is_run_from(id, Path::new("/bin/ls")),
            "older than this child"
        );
        assert!(!is_named_as_a_host(id));
        child.kill().unwrap();
        child.wait().unwrap();
        assert_eq!(comes_from(id, own, &nobody), Err(Stranger::Gone));
    }

    #[test]
    fn waits_when_it_is_told_to() {
        if std::env::var_os(WAITS).is_some() {
            sleep(Duration::from_secs(60));
        }
    }

    fn own() -> PathBuf {
        std::env::current_exe().unwrap()
    }

    fn a_host_macos_knows() -> PathBuf {
        let built = fs::metadata(own()).unwrap();
        let build = format!("{}-{}-{}", built.len(), built.mtime(), built.mtime_nsec());
        let folder = std::env::temp_dir().join(KEPT).join(build);
        let kept = folder.join(HOST);
        if !kept.exists() {
            fs::create_dir_all(&folder).unwrap();
            let new = tempfile::NamedTempFile::new_in(&folder).unwrap();
            fs::copy(own(), new.path()).unwrap();
            new.persist_noclobber(&kept).ok();
        }
        kept
    }

    fn begins(program: &Path) -> Child {
        let mut command = Command::new(program);
        command.args(["--exact", "processes::tests::waits_when_it_is_told_to"]);
        command.env(WAITS, "1").stdout(Stdio::null());
        command.spawn().unwrap()
    }

    #[test]
    fn a_host_from_before_an_update_is_still_the_host() {
        let (folder, old) = (tempfile::tempdir().unwrap(), a_host_macos_knows());
        let (mut host, mut other) = (begins(&old), begins(&own()));
        sleep(Duration::from_millis(2_100));
        let updated = folder.path().join(HOST);
        fs::copy(&old, &updated).unwrap();
        assert!(is_run_from(host.id(), &updated));
        assert!(!is_run_from(other.id(), &updated));
        sleep(Duration::from_millis(1_100));
        let mut later = begins(&old);
        assert!(
            !is_run_from(later.id(), &updated),
            "it began after the update"
        );
        for child in [&mut host, &mut other, &mut later] {
            child.kill().unwrap();
            child.wait().unwrap();
        }
    }
}
