mod desk;
mod offer;
mod roll;

use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::{Child, Command};

pub(crate) use desk::calls_the_roll;
pub(crate) use offer::NO_ANSWER;
pub use offer::{LONGEST_PHRASE, MOST_LINES, Offer, WIDEST, on_one_line};
pub use roll::{MOST_TOLD, Roll, Waits};

use crate::signature;

pub const FLAG: &str = "--menu-bar";
pub const SHOWN: &str = "shown";
pub const UNSEEN: &str = "unseen";
pub const DATA: &str = "--data";
const WINDOWS: [&str; 2] = ["Usta", "ade-ui"];
const AGAIN_AFTER: Duration = Duration::from_secs(5);
const NOT_OURS: &str = "the program of the sign is not signed as Usta is";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lamp {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub again_after: Duration,
}

impl Lamp {
    pub fn beside(host: &Path, store: &Path) -> Option<Self> {
        let beside = WINDOWS.iter().map(|name| host.with_file_name(name));
        let program = beside.into_iter().find(|program| program.is_file())?;
        let args = [FLAG.into(), SHOWN.into(), DATA.into(), store.into()];
        Some(Self {
            program,
            args: args.to_vec(),
            again_after: AGAIN_AFTER,
        })
    }

    pub(crate) async fn lights(&self) -> io::Result<Child> {
        self.lights_unless(signature::is_wrong_at).await
    }

    async fn lights_unless(&self, is_wrong: fn(&Path) -> bool) -> io::Result<Child> {
        let program = self.program.clone();
        let looked = tokio::task::spawn_blocking(move || is_wrong(&program));
        if looked.await.map_err(io::Error::other)? {
            return Err(io::Error::new(ErrorKind::PermissionDenied, NOT_OURS));
        }
        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true);
        ade_core::takes_nothing_along(command.as_std_mut());
        command.spawn()
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
