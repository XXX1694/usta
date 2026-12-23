use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const TRANSLOCATED: &str = "/AppTranslocation/";
const DISKS: &str = "/Volumes/";
const MOUNT: &str = "/sbin/mount";
const READ_ONLY: &str = "read-only";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stray {
    OnItsImage(PathBuf),
    InACopy(PathBuf),
}

impl Stray {
    pub(crate) fn app(&self) -> &Path {
        match self {
            Stray::OnItsImage(app) | Stray::InACopy(app) => app,
        }
    }
}

pub fn strays() -> Option<Stray> {
    let program = std::env::current_exe().ok()?;
    let app = crate::demo::bundle_of(&program)?;
    let listed = Command::new(MOUNT)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    judge(&app, &String::from_utf8_lossy(&listed.stdout))
}

fn judge(app: &Path, mounts: &str) -> Option<Stray> {
    let place = app.to_string_lossy();
    let is_a_copy = place.contains(TRANSLOCATED);
    if !is_a_copy && !place.starts_with(DISKS) {
        return None;
    }
    let mounted = mounts
        .lines()
        .filter_map(Mounted::read)
        .filter(|mounted| app.starts_with(mounted.at))
        .max_by_key(|mounted| mounted.at.len());
    if is_a_copy {
        let original = mounted
            .map(|mounted| Path::new(mounted.from))
            .filter(|from| from.is_absolute());
        return Some(Stray::InACopy(original.unwrap_or(app).to_owned()));
    }
    mounted
        .filter(|mounted| mounted.traits.contains(READ_ONLY))
        .map(|_| Stray::OnItsImage(app.to_owned()))
}

struct Mounted<'a> {
    from: &'a str,
    at: &'a str,
    traits: &'a str,
}

impl<'a> Mounted<'a> {
    fn read(line: &'a str) -> Option<Self> {
        let (places, traits) = line.rsplit_once(" (")?;
        let (from, at) = places.split_once(" on /")?;
        let at = &places[from.len() + " on ".len()..][..at.len() + 1];
        Some(Self { from, at, traits })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOUNTS: &str = "\
/dev/disk3s1s1 on / (apfs, sealed, local, read-only, journaled)
/dev/disk3s5 on /System/Volumes/Data (apfs, local, journaled, nobrowse)
/dev/disk9s1 on /Volumes/Usta (hfs, local, nodev, nosuid, read-only, noowners, quarantine)
/dev/disk8s1 on /Volumes/My Disk (apfs, local, nodev, nosuid, journaled)
/Users/dev/Downloads/Usta.app on /private/var/folders/6z/T/AppTranslocation/0A-1B (nullfs, local, nodev, nosuid, read-only, noowners, quarantine, nobrowse)
";

    fn found(app: &str) -> Option<Stray> {
        judge(Path::new(app), MOUNTS)
    }

    #[test]
    fn an_installed_usta_is_at_home_also_on_another_disk() {
        assert_eq!(found("/Applications/Usta.app"), None);
        assert_eq!(found("/Volumes/My Disk/Apps/Usta.app"), None);
    }

    #[test]
    fn a_disk_image_and_a_copy_macos_made_are_told_apart() {
        assert_eq!(
            found("/Volumes/Usta/Usta.app"),
            Some(Stray::OnItsImage("/Volumes/Usta/Usta.app".into()))
        );
        assert_eq!(
            found("/private/var/folders/6z/T/AppTranslocation/0A-1B/d/Usta.app"),
            Some(Stray::InACopy("/Users/dev/Downloads/Usta.app".into()))
        );
    }
}
