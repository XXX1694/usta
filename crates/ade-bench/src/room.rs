use std::fs;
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
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn sweep(yard: &Path) -> usize {
    let Ok(entries) = fs::read_dir(yard) else {
        return 0;
    };
    entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|room| owner(room).is_some_and(|owner| !lives(owner)))
        .filter(|room| fs::remove_dir_all(room).is_ok())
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
        assert_eq!(sweep(yard.path()), 1);
        assert!(!old.exists() && own.exists() && other.exists());
    }
}
