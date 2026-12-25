use std::ffi::CString;
use std::fmt;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Result, bail};

const LEAST_ROOM_GIB: u64 = 15;
const GIB: u64 = 1 << 30;

#[derive(Debug)]
pub struct Halt(pub String);

impl fmt::Display for Halt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Halt {}

pub struct Limits {
    folder: PathBuf,
    plan_most: f64,
    plan_used: Mutex<f64>,
}

impl Limits {
    pub fn new(folder: &Path, plan_most: u32) -> Self {
        Self {
            folder: folder.to_path_buf(),
            plan_most: f64::from(plan_most) / 100.0,
            plan_used: Mutex::new(0.0),
        }
    }

    pub fn heard(&self, share: Option<f64>) {
        if let (Some(share), Ok(mut used)) = (share, self.plan_used.lock()) {
            *used = share;
        }
    }

    pub fn allow(&self) -> Result<()> {
        let used = self.plan_used.lock().map_or(0.0, |used| *used);
        if used >= self.plan_most {
            bail!(Halt(format!(
                "{:.0} % of the plan are used, the window stops at {:.0} %",
                used * 100.0,
                self.plan_most * 100.0
            )));
        }
        let free = free_gib(&self.folder)?;
        if free < LEAST_ROOM_GIB {
            bail!(Halt(format!(
                "{free} GiB are free on the disk, a run needs {LEAST_ROOM_GIB}"
            )));
        }
        Ok(())
    }
}

fn free_gib(folder: &Path) -> Result<u64> {
    let path = CString::new(folder.as_os_str().as_bytes())?;
    let mut stat = MaybeUninit::<libc::statvfs>::zeroed();
    let told = unsafe { libc::statvfs(path.as_ptr(), stat.as_mut_ptr()) };
    if told != 0 {
        bail!("how much room {folder:?} has is not known");
    }
    let stat = unsafe { stat.assume_init() };
    Ok(u64::from(stat.f_bavail) * stat.f_frsize / GIB)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_of_the_plan_that_is_reached_stops_the_window() {
        let folder = tempfile::tempdir().unwrap();
        let limits = Limits::new(folder.path(), 90);
        limits.heard(Some(0.9));
        let refused = limits.allow().unwrap_err();
        assert!(refused.downcast_ref::<Halt>().is_some());
        assert_eq!(
            refused.to_string(),
            "90 % of the plan are used, the window stops at 90 %"
        );
        limits.heard(None);
        assert!(limits.allow().is_err());
    }

    #[test]
    fn the_room_on_the_disk_is_known() {
        assert!(free_gib(Path::new("/")).is_ok());
        assert!(free_gib(Path::new("/nowhere/at/all")).is_err());
    }
}
