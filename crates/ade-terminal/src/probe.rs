use std::io;
use std::process::{Command, Stdio};

use crate::command::quote;

const MARKER: &str = "usta-has:";

pub fn installed(shell: &str, programs: &[&str]) -> io::Result<Vec<bool>> {
    let line = programs
        .iter()
        .map(|program| {
            format!(
                "command -v {} >/dev/null 2>&1 && echo {MARKER}{program}",
                quote(program)
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    let output = Command::new(shell)
        .args(["-l", "-i", "-c", &line])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()?;
    let printed = String::from_utf8_lossy(&output.stdout);
    Ok(programs
        .iter()
        .map(|program| {
            let expected = format!("{MARKER}{program}");
            printed.lines().any(|line| line.trim() == expected)
        })
        .collect())
}
