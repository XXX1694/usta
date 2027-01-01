use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::safe::leads_outside;

const SETTINGS: &str = ".claude/settings.local.json";
const SHARED_SETTINGS: &str = ".claude/settings.json";
const DISKS: &str = "/Volumes";
const HOOKS: &str = "hooks";
const NOT_AN_OBJECT: &str = "it is not a JSON object";
const WRONG_HOOKS: &str = "\"hooks\" is not an object";
const WRONG_EVENT: &str = "a hook event is not a list";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ground {
    Gone,
    DiskAway(String),
    NotAllowed,
    Closed,
    Silent(String),
    ReadOnly,
    ReadOnlyDisk,
    LinkedAway,
    LinkedSettings,
    LockedSettings,
    BrokenSettings { line: usize, said: String },
    InTheCloud,
}

impl Ground {
    pub fn is_out_of_reach(&self) -> bool {
        matches!(
            self,
            Ground::Gone
                | Ground::DiskAway(_)
                | Ground::NotAllowed
                | Ground::Closed
                | Ground::Silent(_)
        )
    }

    pub fn keeps_usta_deaf(&self) -> bool {
        !matches!(self, Ground::InTheCloud) && !self.leaves_the_settings_alone()
    }

    pub fn leaves_the_settings_alone(&self) -> bool {
        matches!(self, Ground::LinkedSettings | Ground::LockedSettings)
    }
}

pub fn look(root: &Path) -> Option<Ground> {
    look_through(root, Path::new(DISKS), |folder| {
        fs::read_dir(folder).map(|_| ())
    })
}

pub fn is_gone(root: &Path) -> Option<bool> {
    gone_beside(root, Path::new(DISKS))
}

fn gone_beside(root: &Path, disks: &Path) -> Option<bool> {
    if missing_disk(root, disks).is_some() {
        return None;
    }
    match fs::symlink_metadata(root) {
        Ok(_) => Some(false),
        Err(error) if error.kind() == ErrorKind::NotFound => Some(true),
        Err(_) => None,
    }
}

pub fn settings_file(root: &Path) -> PathBuf {
    root.join(SETTINGS)
}

pub fn has_its_own_status_line(root: &Path, ours: &str) -> bool {
    let line = |file: PathBuf| {
        let text = fs::read_to_string(file).unwrap_or_default();
        let settings: Value = serde_json::from_str(&text).unwrap_or_default();
        let command = settings.pointer("/statusLine/command")?.as_str()?;
        Some(command.to_owned())
    };
    let main = main_checkout(root).map(|main| settings_file(&main));
    let shared = root.join(SHARED_SETTINGS);
    let mut files = main.into_iter().chain([settings_file(root), shared]);
    let in_force = files.find_map(line);
    in_force.is_some_and(|command| !command.contains(ours))
}

fn main_checkout(root: &Path) -> Option<PathBuf> {
    let top = root
        .ancestors()
        .find(|folder| folder.join(".git").exists())?;
    let Ok(link) = fs::read_to_string(top.join(".git")) else {
        return Some(top.to_path_buf());
    };
    let kept = top.join(link.trim().strip_prefix("gitdir:")?.trim());
    let worktrees = kept.parent()?;
    match worktrees.file_name()?.to_str()? {
        "worktrees" => worktrees.parent()?.parent().map(Path::to_path_buf),
        _ => Some(top.to_path_buf()),
    }
}

pub fn identity(root: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;

    let found = fs::metadata(root).ok()?;
    Some((found.dev(), found.ino()))
}

fn look_through(
    root: &Path,
    disks: &Path,
    open: impl Fn(&Path) -> io::Result<()>,
) -> Option<Ground> {
    if let Some(disk) = missing_disk(root, disks) {
        return Some(Ground::DiskAway(disk));
    }
    if let Err(error) = open(root) {
        return Some(refused(&error));
    }
    let settings = settings_file(root);
    if is_a_link(&settings) {
        let behind = broken_settings(&settings);
        let is_a_mistake = |ground: &Ground| matches!(ground, Ground::BrokenSettings { .. });
        return behind.filter(is_a_mistake).or(Some(Ground::LinkedSettings));
    }
    if leads_outside(root, &settings) {
        return Some(Ground::LinkedAway);
    }
    if let Some(broken) = broken_settings(&settings) {
        return Some(broken);
    }
    let kept_in = settings
        .parent()
        .filter(|folder| folder.is_dir())
        .unwrap_or(root);
    if let Err(error) = writable(kept_in) {
        return Some(match error.kind() {
            ErrorKind::ReadOnlyFilesystem => Ground::ReadOnlyDisk,
            _ => Ground::ReadOnly,
        });
    }
    if may_only_be_read(&settings) {
        return Some(Ground::LockedSettings);
    }
    waits_in_the_cloud(root).then_some(Ground::InTheCloud)
}

pub fn may_only_be_read(file: &Path) -> bool {
    fs::metadata(file).is_ok_and(|found| found.permissions().readonly())
}

fn is_a_link(file: &Path) -> bool {
    fs::symlink_metadata(file).is_ok_and(|found| found.file_type().is_symlink())
}

fn missing_disk(root: &Path, disks: &Path) -> Option<String> {
    let disk = root.strip_prefix(disks).ok()?.components().next()?;
    let name = disk.as_os_str();
    let is_away = match fs::metadata(disks.join(name)) {
        Ok(found) => !found.is_dir(),
        Err(error) => error.kind() == ErrorKind::NotFound,
    };
    is_away.then(|| name.to_string_lossy().into_owned())
}

fn refused(error: &io::Error) -> Ground {
    match error.raw_os_error() {
        #[cfg(target_os = "macos")]
        Some(libc::EPERM) => Ground::NotAllowed,
        _ => match error.kind() {
            ErrorKind::PermissionDenied => Ground::Closed,
            ErrorKind::NotFound | ErrorKind::NotADirectory => Ground::Gone,
            _ => Ground::Silent(error.to_string()),
        },
    }
}

fn broken_settings(file: &Path) -> Option<Ground> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            return (error.kind() == ErrorKind::PermissionDenied).then_some(Ground::ReadOnly);
        }
    };
    let (line, said) = mistake_in(&text)?;
    Some(Ground::BrokenSettings { line, said })
}

fn mistake_in(text: &str) -> Option<(usize, String)> {
    if text.trim().is_empty() {
        return None;
    }
    let settings: Value = match serde_json::from_str(text) {
        Ok(settings) => settings,
        Err(error) => return Some((error.line().max(1), error.to_string())),
    };
    let Some(settings) = settings.as_object() else {
        return Some((1, NOT_AN_OBJECT.to_owned()));
    };
    let hooks = settings.get(HOOKS)?;
    match hooks.as_object() {
        None => Some((line_of(text, HOOKS), WRONG_HOOKS.to_owned())),
        Some(events) => events
            .iter()
            .find(|(_, groups)| !groups.is_array())
            .map(|(event, _)| (line_of(text, event), WRONG_EVENT.to_owned())),
    }
}

fn line_of(text: &str, key: &str) -> usize {
    let quoted = format!("\"{key}\"");
    text.lines()
        .position(|line| line.contains(&quoted))
        .map_or(1, |line| line + 1)
}

#[cfg(unix)]
fn writable(folder: &Path) -> io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let path = CString::new(folder.as_os_str().as_bytes())?;
    match unsafe { libc::access(path.as_ptr(), libc::W_OK) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

#[cfg(not(unix))]
fn writable(folder: &Path) -> io::Result<()> {
    match fs::metadata(folder)?.permissions().readonly() {
        true => Err(ErrorKind::PermissionDenied.into()),
        false => Ok(()),
    }
}

#[cfg(target_os = "macos")]
fn waits_in_the_cloud(root: &Path) -> bool {
    use std::os::macos::fs::MetadataExt;

    fs::read_dir(root).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let flags = entry.metadata().map(|found| found.st_flags());
            flags.is_ok_and(is_dataless) || is_a_stand_in(&entry.file_name().to_string_lossy())
        })
    })
}

#[cfg(not(target_os = "macos"))]
fn waits_in_the_cloud(_: &Path) -> bool {
    false
}

#[cfg(target_os = "macos")]
fn is_dataless(flags: u32) -> bool {
    const SF_DATALESS: u32 = 0x4000_0000;
    flags & SF_DATALESS != 0
}

#[cfg(target_os = "macos")]
fn is_a_stand_in(name: &str) -> bool {
    name.starts_with('.') && name.ends_with(".icloud")
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn a_folder_on_a_disk_that_is_away_is_not_called_gone() {
        let disks = tempfile::tempdir().unwrap();
        let plugged = disks.path().join("Plugged");
        fs::create_dir_all(plugged.join("shop")).unwrap();

        assert_eq!(
            gone_beside(&plugged.join("shop"), disks.path()),
            Some(false)
        );
        assert_eq!(gone_beside(&plugged.join("sold"), disks.path()), Some(true));
        let on_the_other = disks.path().join("Away/shop");
        assert_eq!(gone_beside(&on_the_other, disks.path()), None);
    }

    fn anywhere(root: &Path, answer: fn() -> io::Result<()>) -> Option<Ground> {
        look_through(root, Path::new("/no/disks"), |_| answer())
    }

    #[test]
    fn macos_saying_no_is_told_apart_from_a_folder_that_is_gone() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let denied = || Err(io::Error::from_raw_os_error(libc::EPERM));
        let closed = || Err(io::Error::from_raw_os_error(libc::EACCES));
        let missing = || Err(io::Error::from_raw_os_error(libc::ENOENT));
        assert_eq!(anywhere(root, denied), Some(Ground::NotAllowed));
        assert_eq!(anywhere(root, closed), Some(Ground::Closed));
        assert_eq!(anywhere(root, missing), Some(Ground::Gone));
        assert_eq!(anywhere(root, || Ok(())), None);
    }

    #[test]
    fn a_disk_with_a_problem_is_not_a_folder_that_was_deleted() {
        let folder = tempfile::tempdir().unwrap();
        for answer in [
            || Err(io::Error::from_raw_os_error(libc::EIO)),
            || Err(io::Error::from_raw_os_error(libc::ESTALE)),
            || Err(io::Error::from_raw_os_error(libc::EMFILE)),
            || Err(io::Error::from_raw_os_error(libc::ETIMEDOUT)),
        ] {
            let found = anywhere(folder.path(), answer);
            assert!(matches!(found, Some(Ground::Silent(_))), "{found:?}");
            assert!(found.is_some_and(|ground| ground.is_out_of_reach()));
        }
    }

    #[test]
    fn a_disk_that_is_not_connected_is_named() {
        let disks = tempfile::tempdir().unwrap();
        fs::create_dir_all(disks.path().join("Work/shop")).unwrap();
        let stands = |place: &str| look_through(&disks.path().join(place), disks.path(), open);
        assert_eq!(stands("Work/shop"), None);
        assert_eq!(stands("Work/cart"), Some(Ground::Gone));
        assert_eq!(
            stands("My Disk/shop"),
            Some(Ground::DiskAway("My Disk".to_owned()))
        );
    }

    fn open(folder: &Path) -> io::Result<()> {
        fs::read_dir(folder).map(|_| ())
    }

    #[test]
    fn what_waits_in_icloud_is_known_by_its_flag_or_its_stand_in() {
        assert!(is_dataless(0x4000_0020));
        assert!(!is_dataless(0x20));
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(look(folder.path()), None);
        fs::write(folder.path().join(".notes.txt.icloud"), "").unwrap();
        assert_eq!(look(folder.path()), Some(Ground::InTheCloud));
    }

    #[test]
    fn a_mistake_is_found_on_its_line() {
        for (text, line) in [
            ("{\n  \"model\": \"opus\",\n  oops\n}", 3),
            ("[]", 1),
            ("{\n  \"hooks\": 3\n}", 2),
            ("{\n \"hooks\": {\n  \"Stop\": {}\n }\n}", 3),
        ] {
            assert_eq!(mistake_in(text).map(|found| found.0), Some(line), "{text}");
        }
        for text in ["", " \n", "{}", "{\"hooks\":{\"Stop\":[]}}"] {
            assert_eq!(mistake_in(text), None, "{text}");
        }
    }
}
