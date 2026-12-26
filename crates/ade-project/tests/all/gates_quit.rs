#![cfg(unix)]

use std::process::{Command, Stdio};
use std::time::Duration;

use ade_project::gates::{run, stop_all};
use ade_project::{Check, Gates};

use crate::own_process::ran_in_its_own_process;

fn alive(pid: &str) -> bool {
    Command::new("/bin/kill")
        .args(["-0", pid])
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[tokio::test(flavor = "multi_thread")]
async fn quitting_ends_running_checks_and_starts_no_more() {
    if ran_in_its_own_process() {
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().to_path_buf();
    let plan = Gates::of([
        Check::new("hang", "sleep 60 & echo $! > child.pid; wait"),
        Check::new("next", "touch next.txt"),
    ]);
    let checking = tokio::spawn(async move { run("/bin/sh", &path, &[], &plan, |_| {}).await });
    let written = folder.path().join("child.pid");
    let child = loop {
        let pid = std::fs::read_to_string(&written).unwrap_or_default();
        if pid.ends_with('\n') {
            break pid.trim().to_owned();
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert!(alive(&child));

    stop_all();

    tokio::time::sleep(Duration::from_millis(600)).await;
    assert!(!alive(&child), "the check outlived Usta");
    assert!(!folder.path().join("next.txt").exists());
    assert!(!checking.is_finished(), "a stopped run has no verdict");
    checking.abort();
}
