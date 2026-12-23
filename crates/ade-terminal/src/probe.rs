use std::io::{self, BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::command::inherited_session_variables;

const FINISHED: &str = "usta-probe-finished";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub lines: Vec<String>,
    pub finished: bool,
}

pub fn ask(shell: &str, question: &str, patience: Duration) -> io::Result<Answer> {
    let mut command = Command::new(shell);
    for variable in inherited_session_variables() {
        command.env_remove(variable);
    }
    let mut child = command
        .args([
            "-l",
            "-i",
            "-c",
            &format!("{question}; echo; echo {FINISHED}"),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let Some(stdout) = child.stdout.take() else {
        return Err(io::Error::other("the shell gave no output to read"));
    };
    let (lines, printed) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line).trim().to_owned();
            if lines.send(line).is_err() {
                break;
            }
        }
    });

    let deadline = Instant::now() + patience;
    let mut answer = Answer::default();
    while !answer.finished {
        let left = deadline.saturating_duration_since(Instant::now());
        let Ok(line) = printed.recv_timeout(left) else {
            break;
        };
        if line == FINISHED {
            answer.finished = true;
        } else if !line.is_empty() {
            answer.lines.push(line);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Ok(answer)
}
