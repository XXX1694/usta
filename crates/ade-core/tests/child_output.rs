#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use ade_core::output_of;

const MIB: usize = 1024 * 1024;

fn sh(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]).stdin(Stdio::null());
    command
}

#[test]
fn a_grandchild_that_keeps_the_pipe_is_not_waited_for() {
    let begun = Instant::now();
    let output = output_of(&mut sh("printf said; printf wrong >&2; sleep 60 & exit 3")).unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(output.stdout, b"said");
    assert_eq!(output.stderr, b"wrong");
    assert!(begun.elapsed() < Duration::from_secs(15));
}

#[test]
fn megabytes_come_whole_also_when_somebody_keeps_the_pipe() {
    let script = "sleep 60 & head -c 8388608 /dev/zero | tr '\\0' a; \
                  head -c 3145728 /dev/zero | tr '\\0' b >&2; printf end";
    let output = output_of(&mut sh(script)).unwrap();
    assert_eq!(output.stdout.len(), 8 * MIB + 3);
    assert!(output.stdout.ends_with(b"aend"));
    assert!(output.stdout[..8 * MIB].iter().all(|byte| *byte == b'a'));
    assert_eq!(output.stderr.len(), 3 * MIB);
    assert!(output.stderr.iter().all(|byte| *byte == b'b'));
}

#[test]
fn a_child_may_think_longer_than_the_grace() {
    let output = output_of(&mut sh("printf one; sleep 3; printf two")).unwrap();
    assert_eq!(output.stdout, b"onetwo");
}

#[test]
fn a_child_may_close_its_pipes_and_go_on() {
    let output = output_of(&mut sh("printf one; exec >&- 2>&-; sleep 1; exit 4")).unwrap();
    assert_eq!(output.stdout, b"one");
    assert_eq!(output.status.code(), Some(4));
}

#[test]
fn what_a_grandchild_says_soon_after_still_counts() {
    let output = output_of(&mut sh("printf one; (sleep 0.3; printf two) &")).unwrap();
    assert_eq!(output.stdout, b"onetwo");
}

#[test]
fn a_grandchild_that_never_stops_talking_is_left() {
    let begun = Instant::now();
    let flood = "printf first; yes & exit 0";
    let output = output_of(&mut sh(flood)).unwrap();
    assert!(output.stdout.starts_with(b"first"));
    let drip = "printf first; (while echo x; do sleep 0.01; done) & exit 0";
    let output = output_of(&mut sh(drip)).unwrap();
    assert!(output.stdout.starts_with(b"first"));
    assert!(begun.elapsed() < Duration::from_secs(30));
}

#[test]
fn many_at_once_all_end() {
    std::thread::scope(|scope| {
        let asked: Vec<_> = (0..24)
            .map(|number| {
                scope.spawn(move || {
                    let script = format!("printf {number}; head -c 200000 /dev/zero");
                    output_of(&mut sh(&script)).unwrap().stdout.len()
                })
            })
            .collect();
        for (number, said) in asked.into_iter().enumerate() {
            assert_eq!(said.join().unwrap(), 200_000 + number.to_string().len());
        }
    });
}
