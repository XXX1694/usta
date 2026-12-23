use std::io::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::{Mutex, PoisonError};
use std::thread;

use crate::program::Program;

const SHELL: &str = "/bin/sh";
const SIMULATOR: &str = "USTA_SIMULATOR";
const WATCHES: &str = r#"trap '' HUP INT TERM
read -r word && exit 0
exec "$@" shutdown "$USTA_SIMULATOR""#;

pub(super) struct Watchdog {
    process: Mutex<Option<Child>>,
}

impl Watchdog {
    pub(super) fn over(simctl: &Program, udid: &str) -> Self {
        let mut command = simctl.through(Path::new(SHELL), WATCHES, &[]).command(&[]);
        let started = ade_core::takes_nothing_along(&mut command)
            .env(SIMULATOR, udid)
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| tracing::warn!(%error, "nobody watches over a simulator"));
        Self {
            process: Mutex::new(started.ok()),
        }
    }

    pub(super) fn leaves(&self) {
        let watching = self
            .process
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(mut process) = watching else {
            return;
        };
        if let Some(mut told) = process.stdin.take() {
            let _ = told.write_all(b"\n");
        }
        thread::spawn(move || process.wait());
    }
}

impl Drop for Watchdog {
    fn drop(&mut self) {
        self.leaves();
    }
}
