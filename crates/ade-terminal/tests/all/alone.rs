#![cfg(target_os = "macos")]

use std::fs::File;
use std::io::Read;
use std::os::fd::FromRawFd;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use ade_terminal::{Command, SpawnOptions, Terminal};

use crate::own_process::ran_in_its_own_process;

const LIVES: &str = "echo it-lives; sleep 60";

fn a_pipe_that_everybody_inherits() -> (File, File) {
    let mut ends = [0; 2];
    assert_eq!(unsafe { libc::pipe(ends.as_mut_ptr()) }, 0);
    unsafe { (File::from_raw_fd(ends[0]), File::from_raw_fd(ends[1])) }
}

#[tokio::test]
async fn a_terminal_takes_no_pipe_of_the_app_along() {
    if ran_in_its_own_process() {
        return;
    }
    let (mut reads, writes) = a_pipe_that_everybody_inherits();
    let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", LIVES]));
    let (terminal, _events) = Terminal::spawn(options).unwrap();
    let begun = Instant::now();
    while !terminal.screen_text().contains("it-lives") {
        assert!(
            begun.elapsed() < Duration::from_secs(15),
            "it never started"
        );
        thread::sleep(Duration::from_millis(20));
    }
    drop(writes);
    let (ended, end) = channel();
    thread::spawn(move || {
        let mut said = Vec::new();
        ended.send(reads.read_to_end(&mut said).unwrap()).ok();
    });
    let read = end.recv_timeout(Duration::from_secs(5));
    assert!(!terminal.has_exited(), "the terminal still runs");
    assert_eq!(read, Ok(0), "the terminal holds the pipe of the app");
}
