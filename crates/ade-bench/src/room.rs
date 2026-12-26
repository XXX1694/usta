use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::files::yard;

pub struct Room(PathBuf);

impl Room {
    pub fn named(name: &str) -> Result<Self> {
        Ok(Self(yard()?.join(format!("{}-{name}", std::process::id()))))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = clear(&self.0);
    }
}

fn clear(folder: &Path) -> io::Result<()> {
    fs::remove_dir_all(folder).or_else(|_| {
        open_up(folder);
        fs::remove_dir_all(folder)
    })
}

fn open_up(folder: &Path) {
    let _ = fs::set_permissions(folder, Permissions::from_mode(0o700));
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            open_up(&entry.path());
        }
    }
}

pub fn sweep(yard: &Path) -> usize {
    let Ok(entries) = fs::read_dir(yard) else {
        return 0;
    };
    entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|room| owner(room).is_some_and(|owner| !lives(owner)))
        .filter(|room| clear(room).is_ok())
        .count()
}

fn owner(room: &Path) -> Option<i32> {
    let name = room.file_name()?.to_str()?;
    name.split_once('-')?.0.parse().ok().filter(|it| *it > 1)
}

fn lives(process: i32) -> bool {
    let told = unsafe { libc::kill(process, 0) };
    told == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_rooms_of_a_bench_that_is_gone_are_swept() {
        let yard = tempfile::tempdir().unwrap();
        let mut gone = std::process::Command::new("/usr/bin/true").spawn().unwrap();
        gone.wait().unwrap();
        let old = yard.path().join(format!("{}-usta-slot-after-1", gone.id()));
        let own = yard
            .path()
            .join(format!("{}-usta-slot-after-1", std::process::id()));
        let other = yard.path().join("notes");
        for folder in [&old, &own, &other] {
            fs::create_dir_all(folder.join("repo")).unwrap();
        }
        let locked = old.join("tmp/closed");
        fs::create_dir_all(locked.join("inside")).unwrap();
        fs::set_permissions(&locked, Permissions::from_mode(0o000)).unwrap();
        assert_eq!(sweep(yard.path()), 1);
        assert!(!old.exists() && own.exists() && other.exists());
    }
}
