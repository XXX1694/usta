#![allow(clippy::unwrap_used, clippy::expect_used)]

mod bases;
mod far;
mod server;
mod shop;

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(120);

fn asks(program: &str, args: &[&str]) -> String {
    let told = Command::new(program).args(args).output().unwrap();
    let complaint = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(told.status.success(), "{program} {args:?}: {complaint}");
    String::from_utf8_lossy(&told.stdout).trim().to_owned()
}

fn runs(line: &str, folder: &Path) -> bool {
    let mut shell = Command::new("/bin/sh");
    let status = shell.args(["-c", line]).current_dir(folder).status();
    status.unwrap().success()
}

fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(500));
    }
}
