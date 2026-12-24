#![cfg(target_os = "macos")]

use std::io::{self, PipeReader, PipeWriter, Read};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{starts_alone, takes_nothing_along};

use crate::own_process::ran_in_its_own_process;

fn a_pipe_that_everybody_inherits() -> (PipeReader, PipeWriter) {
    let (reads, writes) = io::pipe().unwrap();
    assert_eq!(
        unsafe { libc::fcntl(writes.as_raw_fd(), libc::F_SETFD, 0) },
        0
    );
    (reads, writes)
}

fn long() -> Command {
    let mut command = Command::new("/bin/sleep");
    command.arg("60").stdin(Stdio::null());
    command
}

fn holds(mut reads: PipeReader, writes: PipeWriter, mut child: Child) -> bool {
    drop(writes);
    let (ended, end) = channel();
    thread::spawn(move || ended.send(reads.read_to_end(&mut Vec::new()).is_ok()).ok());
    let holds = end.recv_timeout(Duration::from_secs(2)).is_err();
    assert!(child.try_wait().unwrap().is_none(), "it still runs");
    child.kill().unwrap();
    child.wait().unwrap();
    holds
}

#[test]
fn who_starts_alone_holds_no_pipe_of_the_app() {
    if ran_in_its_own_process() {
        return;
    }
    let (reads, writes) = a_pipe_that_everybody_inherits();
    let child = long().spawn().unwrap();
    assert!(holds(reads, writes, child), "this is how it went wrong");

    let (reads, writes) = a_pipe_that_everybody_inherits();
    let child = takes_nothing_along(&mut long()).spawn().unwrap();
    assert!(!holds(reads, writes, child));

    let forked = || unsafe { long().pre_exec(|| Ok(())).spawn().unwrap() };
    let (reads, writes) = a_pipe_that_everybody_inherits();
    let child = starts_alone(forked);
    assert!(
        !holds(reads, writes, child),
        "a start that somebody else writes"
    );

    let (reads, writes) = a_pipe_that_everybody_inherits();
    let child = forked();
    assert!(
        holds(reads, writes, child),
        "only the start that asked is alone"
    );
}

#[test]
fn a_program_that_is_not_there_is_still_told() {
    let gone = || Command::new("/nowhere/at-all");
    assert!(takes_nothing_along(&mut gone()).spawn().is_err());
    let forked = || unsafe { gone().pre_exec(|| Ok(())).spawn() };
    assert!(starts_alone(forked).is_err());
}

const WAKES_AFTER: &str = "USTA_TEST_WAKES_AFTER";

unsafe extern "C" {
    safe fn notify_is_valid_token(token: libc::c_int) -> bool;
}

fn a_child_is_started_while_another_thread_wakes_the_system(after: Duration) {
    let (go, gone) = channel();
    let wakes = thread::spawn(move || {
        gone.recv().unwrap();
        let begun = Instant::now();
        while begun.elapsed() < after {}
        notify_is_valid_token(0);
    });
    let mut short = Command::new("/usr/bin/true");
    let short = takes_nothing_along(&mut short);
    go.send(()).unwrap();
    let ended = short.spawn().unwrap().wait().unwrap();
    wakes.join().unwrap();
    assert!(ended.success(), "it died before it ran: {ended:?}");
}

#[test]
fn a_child_lives_whatever_the_other_threads_do_when_it_starts() {
    if let Ok(after) = std::env::var(WAKES_AFTER) {
        let after = Duration::from_micros(after.parse().unwrap());
        return a_child_is_started_while_another_thread_wakes_the_system(after);
    }
    let test = thread::current();
    let test = test.name().unwrap();
    for after in (0..400).step_by(10) {
        let told = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture"])
            .env(WAKES_AFTER, after.to_string())
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&told.stderr);
        assert!(told.status.success(), "after {after} microseconds: {said}");
    }
}
