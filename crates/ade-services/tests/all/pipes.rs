use std::fs;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_services::{Log, Page, Pipe, Ring};
use tempfile::TempDir;

use crate::support::until;

const BEAT: Duration = Duration::from_millis(100);
const SHELL: &str = "/bin/sh";

fn runs(line: &str) -> Child {
    let mut shell = Command::new(SHELL);
    let shell = shell.args(["-c", line]).stdin(Stdio::null());
    shell.stdout(Stdio::null()).spawn().unwrap()
}

fn texts(page: &Page) -> Vec<&str> {
    page.lines.iter().map(|line| &*line.text).collect()
}

fn left_in(folder: &Path) -> usize {
    fs::read_dir(folder).unwrap().count()
}

#[test]
fn a_command_in_a_terminal_is_read_without_a_file_on_the_disk() {
    let room = TempDir::new().unwrap();
    let folder = room.path().join("it's logs");
    let pipe = Pipe::made_in(&folder).unwrap();
    let line = pipe.line(SHELL, "echo one; echo 'ERROR two' >&2 # both");
    let made = fs::read_dir(&folder).unwrap().next().unwrap().unwrap();
    let about = made.metadata().unwrap();
    assert!(about.file_type().is_fifo());
    assert_eq!(about.permissions().mode() & 0o777, 0o600);
    let log = Log::of_a_terminal(pipe, BEAT, || {}).unwrap();
    let mut shell = runs(&line);
    assert!(until(|| log.page().is_over));
    shell.wait().unwrap();
    let page = log.page();
    assert_eq!(texts(&page), ["one", "ERROR two"]);
    assert_eq!(page.groups.len(), 1);
    drop(log);
    assert_eq!(left_in(&folder), 0);
    runs(&line).wait().unwrap();
    assert_eq!(left_in(&folder), 0, "without the pipe nothing runs");
}

#[test]
fn whoever_stops_listening_ends_the_command() {
    let room = TempDir::new().unwrap();
    let pipe = Pipe::made_in(room.path()).unwrap();
    let line = pipe.line(SHELL, "while echo more; do sleep 0.05; done");
    let log = Log::of_a_terminal(pipe, BEAT, || {}).unwrap();
    let mut shell = runs(&line);
    assert!(until(|| log.page().lines.len() > 3));
    drop(log);
    assert!(until(|| shell.try_wait().unwrap().is_some()));

    let unheard = Pipe::made_in(room.path()).unwrap();
    let log = Log::of_a_terminal(unheard, BEAT, || {}).unwrap();
    drop(log);
    assert!(until(|| left_in(room.path()) == 0));
}

#[test]
fn fish_is_spoken_to_in_its_own_words() {
    let room = TempDir::new().unwrap();
    let pipe = Pipe::made_in(room.path()).unwrap();
    let line = pipe.line("/opt/homebrew/bin/fish", "tail -f a");
    assert!(line.contains("&& begin; tail -f a\nend 2>&1 | "), "{line}");
}

#[test]
fn errors_of_one_kind_stand_together_with_one_example() {
    let (mut ring, now) = (Ring::that_groups(), Instant::now());
    let mut told = String::new();
    for number in 1..=35 {
        told.push_str(&format!("10:00:{number:02} INFO order {number} paid\n"));
        if number % 5 == 0 {
            told.push_str(&format!(
                "10:00:{number:02} ERROR payment {number} failed\n    at charge (pay.js:{number})\n"
            ));
        }
        if number % 7 == 0 {
            told.push_str(&format!(
                "Traceback (most recent call last):\n  File \"/app/shop.py\", line {number}\n\
                 ValueError: bad order {number}\n"
            ));
        }
    }
    ring.push(told.as_bytes(), now);
    let page = ring.page();
    let groups: Vec<(&str, u64)> = page
        .groups
        .iter()
        .map(|group| (group.title.as_str(), group.count))
        .collect();
    let mut sorted = groups.clone();
    sorted.sort_unstable();
    let wanted = [
        ("ERROR payment … failed", 7),
        ("ValueError: bad order …", 5),
    ];
    assert_eq!(sorted, wanted);
    let example = |title: &str| {
        let group = page.groups.iter().find(|group| group.title == title);
        let lines: Vec<Arc<str>> = group.unwrap().example.clone();
        lines
            .iter()
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        example("ERROR payment … failed"),
        [
            "10:00:05 ERROR payment 5 failed",
            "    at charge (pay.js:5)"
        ]
    );
    assert_eq!(example("ValueError: bad order …").len(), 3);
}
