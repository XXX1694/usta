use std::fs::{self, File};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::find_program;
use tempfile::TempDir;

use crate::error::DeviceError;
use crate::loans::{Loan, Loans, kill_process};

const APPLICATIONS: [&str; 4] = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
];
const COMMANDS: [&str; 4] = ["google-chrome", "chromium", "chromium-browser", "chrome"];
const COMMAND_PIPE: i32 = 3;
const ANSWER_PIPE: i32 = 4;
const SPARE_DESCRIPTORS_FROM: i32 = 10;
const LAST_WORDS: Duration = Duration::from_secs(3);
const CLEARING_TRIES: u32 = 4;
const CLEARING_PAUSE: Duration = Duration::from_millis(25);

pub const INSTALL_HINT: &str = "brew install --cask google-chrome";
pub const VIEWPORT: (u32, u32) = (1280, 800);

pub fn locate() -> Result<PathBuf, DeviceError> {
    APPLICATIONS
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .or_else(|| COMMANDS.iter().find_map(|name| find_program(name, &[])))
        .ok_or_else(|| DeviceError::missing("Chrome", INSTALL_HINT))
}

pub(crate) struct Chrome {
    child: Child,
    _profile: TempDir,
    _loan: Loan,
}

pub(crate) struct Launched {
    pub chrome: Chrome,
    pub answers: File,
    pub commands: File,
}

pub(crate) fn launch(program: &Path, loans: &Loans) -> Result<Launched, DeviceError> {
    let profile = tempfile::Builder::new().prefix("usta-chrome-").tempdir()?;
    let (commands_for_chrome, commands) = pipe()?;
    let (answers, answers_from_chrome) = pipe()?;
    let reads = commands_for_chrome.as_raw_fd();
    let writes = answers_from_chrome.as_raw_fd();
    let mut command = Command::new(program);
    command
        .arg("--headless=new")
        .arg("--remote-debugging-pipe")
        .arg(format!("--user-data-dir={}", profile.path().display()))
        .arg(format!("--window-size={},{}", VIEWPORT.0, VIEWPORT.1))
        .args([
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-extensions",
            "--disable-sync",
            "--disable-component-update",
            "--disable-background-networking",
            "--mute-audio",
            "--use-mock-keychain",
            "about:blank",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    ade_core::takes_nothing_along(&mut command);
    unsafe {
        command.pre_exec(move || hand_over(reads, writes));
    }
    let child = command.spawn()?;
    drop(commands_for_chrome);
    drop(answers_from_chrome);
    let (process, left_behind) = (child.id(), profile.path().to_owned());
    let loan = loans.lend(move || {
        kill_process(process);
        cleared(&left_behind);
    });
    Ok(Launched {
        chrome: Chrome {
            child,
            _profile: profile,
            _loan: loan,
        },
        answers: File::from(answers),
        commands: File::from(commands),
    })
}

fn cleared(profile: &Path) {
    for _ in 0..CLEARING_TRIES {
        if fs::remove_dir_all(profile).is_ok() || !profile.exists() {
            return;
        }
        thread::sleep(CLEARING_PAUSE);
    }
}

fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut ends = [0; 2];
    if unsafe { libc::pipe(ends.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let owned = unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) };
    for end in ends {
        if unsafe { libc::fcntl(end, libc::F_SETFD, libc::FD_CLOEXEC) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(owned)
}

fn hand_over(reads: i32, writes: i32) -> io::Result<()> {
    unsafe {
        let reads = libc::fcntl(reads, libc::F_DUPFD, SPARE_DESCRIPTORS_FROM);
        let writes = libc::fcntl(writes, libc::F_DUPFD, SPARE_DESCRIPTORS_FROM);
        if reads < 0
            || writes < 0
            || libc::dup2(reads, COMMAND_PIPE) < 0
            || libc::dup2(writes, ANSWER_PIPE) < 0
        {
            return Err(io::Error::last_os_error());
        }
        libc::close(reads);
        libc::close(writes);
    }
    Ok(())
}

impl Chrome {
    pub(crate) fn has_left(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
    }

    pub(crate) fn see_out(&mut self) {
        let deadline = Instant::now() + LAST_WORDS;
        while Instant::now() < deadline {
            if self.has_left() {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Chrome {
    fn drop(&mut self) {
        if !self.has_left() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_chrome_of_usta_never_asks_for_the_keychain_of_the_person() {
        let room = tempfile::tempdir().unwrap();
        let program = room.path().join("chrome");
        fs::write(&program, "#!/bin/sh\necho \"$@\" > \"$0.told\"\n").unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let mut launched = launch(&program, &Loans::default()).unwrap();
        launched.chrome.see_out();
        let told = fs::read_to_string(room.path().join("chrome.told")).unwrap();
        assert!(told.contains("--use-mock-keychain"), "{told}");
    }
}
