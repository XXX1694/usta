use std::env;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::ChildOutput;

use crate::error::{DeviceError, SILENT};
use crate::leash::Leash;

const POLL: Duration = Duration::from_millis(20);
const UTF8_LOCALE: &str = "en_US.UTF-8";
const USUAL_PLACES: [&str; 3] = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"];

pub fn find_program(name: &str, also_in: &[PathBuf]) -> Option<PathBuf> {
    let on_path = env::var_os("PATH")
        .map(|path| env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default();
    also_in
        .iter()
        .cloned()
        .chain(on_path)
        .chain(USUAL_PLACES.iter().map(PathBuf::from))
        .map(|folder| folder.join(name))
        .find(|candidate| is_runnable(candidate))
}

fn is_runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    path: PathBuf,
    leading: Vec<String>,
}

impl Program {
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            leading: Vec::new(),
        }
    }

    pub fn with(mut self, leading: &[&str]) -> Self {
        self.leading
            .extend(leading.iter().map(|part| (*part).to_owned()));
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.path);
        command.args(&self.leading).args(args);
        command
    }

    pub fn text(&self, args: &[&str], patience: Duration) -> Result<String, DeviceError> {
        let bytes = self.output(args, patience)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn output(&self, args: &[&str], patience: Duration) -> Result<Vec<u8>, DeviceError> {
        let child = self
            .command(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        self.outcome(child, args, patience, &Leash::default())
    }

    pub(crate) fn text_on(
        &self,
        leash: &Leash,
        args: &[&str],
        patience: Duration,
    ) -> Result<String, DeviceError> {
        if leash.is_cut() {
            return Err(self.given_up(args));
        }
        let child = self
            .command(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let bytes = self.outcome(child, args, patience, leash)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub fn fed(
        &self,
        args: &[&str],
        input: &str,
        patience: Duration,
    ) -> Result<String, DeviceError> {
        let mut child = self
            .command(args)
            .env("LC_ALL", UTF8_LOCALE)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        pour(child.stdin.take(), input.to_owned());
        let bytes = self.outcome(child, args, patience, &Leash::default())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub(crate) fn fed_unwaited(&self, args: &[&str], input: &str) -> Result<(), DeviceError> {
        let mut child = self
            .command(args)
            .env("LC_ALL", UTF8_LOCALE)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        if let Some(mut pipe) = child.stdin.take() {
            pipe.write_all(input.as_bytes())?;
        }
        Ok(())
    }

    pub(crate) fn through(&self, shell: &Path, script: &str, words: &[&str]) -> Program {
        let mut leading = vec!["-c".to_owned(), script.to_owned(), self.name()];
        leading.extend(words.iter().map(|word| (*word).to_owned()));
        leading.push(self.path.to_string_lossy().into_owned());
        leading.extend(self.leading.iter().cloned());
        Program {
            path: shell.to_owned(),
            leading,
        }
    }

    fn outcome(
        &self,
        mut child: Child,
        args: &[&str],
        patience: Duration,
        leash: &Leash,
    ) -> Result<Vec<u8>, DeviceError> {
        leash.hold(child.id());
        let mut heard = ChildOutput::of(&mut child);
        let deadline = Instant::now() + patience;
        let status = loop {
            if leash.is_cut() {
                child.kill()?;
                child.wait()?;
                return Err(self.given_up(args));
            }
            if let Some(status) = child.try_wait()? {
                leash.let_go();
                break status;
            }
            if Instant::now() >= deadline {
                leash.let_go();
                child.kill()?;
                child.wait()?;
                return Err(DeviceError::TimedOut(self.spoken(args)));
            }
            heard.listen(POLL);
        };
        let (printed, complained) = heard.rest();
        if status.success() {
            return Ok(printed);
        }
        let said = if complained.is_empty() {
            printed
        } else {
            complained
        };
        Err(DeviceError::Failed {
            program: self.spoken(args),
            detail: last_lines(&String::from_utf8_lossy(&said)),
        })
    }

    fn given_up(&self, args: &[&str]) -> DeviceError {
        DeviceError::Refused(format!("{} was given up", self.spoken(args)))
    }

    fn spoken(&self, args: &[&str]) -> String {
        let mut words = vec![self.name()];
        words.extend(self.leading.iter().cloned());
        words.extend(args.iter().take(4).map(|part| (*part).to_owned()));
        words.join(" ")
    }
}

fn pour<W: Write + Send + 'static>(pipe: Option<W>, input: String) {
    thread::spawn(move || {
        if let Some(mut pipe) = pipe {
            let _ = pipe.write_all(input.as_bytes());
        }
    });
}

fn last_lines(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let from = lines.len().saturating_sub(4);
    let kept = lines[from..].join(" / ");
    if kept.is_empty() {
        SILENT.to_owned()
    } else {
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(60);

    #[test]
    fn a_pipe_somebody_took_along_does_not_hold_a_tool_for_ever() {
        let sh = Program::at("/bin/sh");
        let begun = Instant::now();
        let said = sh.text(&["-c", "printf said; sleep 30 &"], LONG).unwrap();
        assert_eq!(said, "said");
        let wrong = sh.text(&["-c", "echo wrong >&2; sleep 30 & exit 3"], LONG);
        assert!(wrong.unwrap_err().to_string().contains("wrong"));
        assert!(begun.elapsed() < Duration::from_secs(20));
    }
}
