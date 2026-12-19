use std::io::{self, BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::command::quote;

const MARKER: &str = "usta-has:";
const FINISHED: &str = "usta-probe-finished";
const PATIENCE: Duration = Duration::from_secs(10);

pub fn installed(shell: &str, programs: &[&str]) -> io::Result<Vec<bool>> {
    installed_within(shell, programs, PATIENCE)
}

pub fn installed_within(
    shell: &str,
    programs: &[&str],
    patience: Duration,
) -> io::Result<Vec<bool>> {
    let mut checks = programs
        .iter()
        .map(|program| {
            format!(
                "command -v {} >/dev/null 2>&1 && echo {MARKER}{program}",
                quote(program)
            )
        })
        .collect::<Vec<_>>();
    checks.push(format!("echo {FINISHED}"));
    let mut child = Command::new(shell)
        .args(["-l", "-i", "-c", &checks.join("; ")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let Some(stdout) = child.stdout.take() else {
        return Err(io::Error::other("the shell gave no output to read"));
    };
    let (lines, printed) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if lines.send(line).is_err() {
                break;
            }
        }
    });

    let deadline = Instant::now() + patience;
    let mut found = vec![false; programs.len()];
    let mut finished = false;
    while !finished {
        let left = deadline.saturating_duration_since(Instant::now());
        let Ok(line) = printed.recv_timeout(left) else {
            break;
        };
        let line = line.trim();
        finished = line == FINISHED;
        if let Some(name) = line.strip_prefix(MARKER) {
            for (known, program) in found.iter_mut().zip(programs) {
                *known |= name == *program;
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    if finished {
        Ok(found)
    } else {
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "the shell did not finish answering in time",
        ))
    }
}
