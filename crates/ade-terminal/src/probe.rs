use std::io::{self, BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::command::quote;

const FOUND: &str = "usta-has:";
const VERSION: &str = "usta-version:";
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
    let checks = programs
        .iter()
        .map(|program| {
            format!(
                "command -v {} >/dev/null 2>&1 && echo {FOUND}{program}",
                quote(program)
            )
        })
        .collect::<Vec<_>>();
    let said = ask(shell, &checks.join("; "), patience)?;
    Ok(programs
        .iter()
        .map(|program| {
            said.iter()
                .any(|line| line.strip_prefix(FOUND) == Some(*program))
        })
        .collect())
}

pub fn version(shell: &str, program: &str) -> io::Result<Option<String>> {
    version_within(shell, program, PATIENCE)
}

pub fn version_within(
    shell: &str,
    program: &str,
    patience: Duration,
) -> io::Result<Option<String>> {
    let question = format!(
        "command {} --version 2>/dev/null | sed 's/^/{VERSION}/'",
        quote(program)
    );
    let said = ask(shell, &question, patience)?;
    Ok(said
        .iter()
        .find_map(|line| line.strip_prefix(VERSION))
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .map(str::to_owned))
}

fn ask(shell: &str, question: &str, patience: Duration) -> io::Result<Vec<String>> {
    let mut child = Command::new(shell)
        .args(["-l", "-i", "-c", &format!("{question}; echo {FINISHED}")])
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
    let mut said = Vec::new();
    let mut finished = false;
    while !finished {
        let left = deadline.saturating_duration_since(Instant::now());
        let Ok(line) = printed.recv_timeout(left) else {
            break;
        };
        let line = line.trim();
        finished = line == FINISHED;
        said.push(line.to_owned());
    }
    let _ = child.kill();
    let _ = child.wait();
    if finished {
        Ok(said)
    } else {
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "the shell did not finish answering in time",
        ))
    }
}
