use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use super::Failed;
use super::picture::{NAME, keep, leave_no_draft};

pub const DOOR: &str = "--read-pasteboard";
pub const LIMIT: Duration = Duration::from_secs(2);
const TO_START: Duration = Duration::from_secs(10);
const FOR_THE_PERSON: Duration = Duration::from_secs(30);
const TO_WRITE: Duration = Duration::from_secs(10);
const SPARE: Duration = Duration::from_secs(3);
const READS: &str = "reads";
const ASKS: &str = "asks";
const GOT: &str = "got";

static READER: OnceLock<PathBuf> = OnceLock::new();

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub name: String,
    pub written: isize,
    pub folder: PathBuf,
}

pub fn read_with(program: PathBuf) {
    READER.set(program).ok();
}

pub fn fetch(board: &Board) -> Result<PathBuf, Failed> {
    let program = match READER.get() {
        Some(program) => program.clone(),
        None => std::env::current_exe().map_err(|_| Failed::NotCome)?,
    };
    let mut reader = Command::new(program);
    reader
        .arg(DOOR)
        .args([&board.name, &board.written.to_string()])
        .arg(&board.folder);
    told_by(reader, &board.folder)
}

fn told_by(mut reader: Command, folder: &Path) -> Result<PathBuf, Failed> {
    let mut reader = reader
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Failed::NotCome)?;
    let answer = match reader.stdout.take() {
        Some(told) => hear(told, folder),
        None => Err(Failed::NotCome),
    };
    ends(&mut reader);
    if answer.is_err() {
        leave_no_draft(folder);
    }
    answer
}

fn hear(told: ChildStdout, folder: &Path) -> Result<PathBuf, Failed> {
    let lines = lines_of(told);
    let is_guarded = match lines.recv_timeout(TO_START) {
        Ok(line) if line == READS => false,
        Ok(line) if line == ASKS => true,
        _ => return Err(Failed::NotCome),
    };
    let limit = if is_guarded { FOR_THE_PERSON } else { LIMIT };
    match lines.recv_timeout(limit) {
        Ok(line) if line == GOT => {}
        _ if is_guarded => return Err(Failed::Forbidden),
        Ok(_) => return Err(Failed::NotCome),
        Err(_) => return Err(Failed::Silent),
    }
    let name = lines.recv_timeout(TO_WRITE).map_err(|_| Failed::NotCome)?;
    let file = folder.join(&name);
    let is_ours = file.file_stem().is_some_and(|stem| stem == NAME)
        && file.parent().is_some_and(|parent| parent == folder);
    match is_ours {
        true => Ok(file),
        false => Err(Failed::NotCome),
    }
}

fn lines_of(told: ChildStdout) -> Receiver<String> {
    let (tells, lines) = channel();
    thread::spawn(move || {
        for line in BufReader::new(told).lines().map_while(Result::ok) {
            if tells.send(line).is_err() {
                return;
            }
        }
        tells.send(String::new()).ok();
    });
    lines
}

fn ends(reader: &mut Child) {
    reader.kill().ok();
    reader.wait().ok();
}

pub fn serve(board: &Board) -> std::io::Result<()> {
    let is_guarded = is_guarded(&board.name);
    end_alone_after(match is_guarded {
        true => FOR_THE_PERSON + TO_WRITE + SPARE,
        false => LIMIT + TO_WRITE + SPARE,
    });
    say(if is_guarded { ASKS } else { READS })?;
    let Some((kind, bytes)) = picture_on(board) else {
        return Ok(());
    };
    say(GOT)?;
    let name = format!("{NAME}.{kind}");
    keep(&board.folder, &name, &bytes)?;
    say(&name)
}

#[cfg(target_os = "macos")]
fn end_alone_after(time: Duration) {
    unsafe { libc::alarm(u32::try_from(time.as_secs()).unwrap_or(u32::MAX)) };
}

#[cfg(not(target_os = "macos"))]
fn end_alone_after(_: Duration) {}

fn is_guarded(name: &str) -> bool {
    #[cfg(target_os = "macos")]
    return super::board::is_guarded(name);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = name;
        false
    }
}

fn say(word: &str) -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{word}")?;
    out.flush()
}

fn picture_on(board: &Board) -> Option<(&'static str, Vec<u8>)> {
    #[cfg(target_os = "macos")]
    return super::board::picture_on(board);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = board;
        None
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn answered(folder: &Path, says: &str) -> Result<PathBuf, Failed> {
        let mut reader = Command::new("/bin/sh");
        reader.args(["-c", says]).current_dir(folder);
        told_by(reader, folder)
    }

    #[test]
    fn a_reader_that_macos_holds_up_waits_for_the_person() {
        let home = tempfile::tempdir().unwrap();
        let allowed = "echo asks; sleep 3; echo got; echo picture.png";
        assert!(LIMIT < Duration::from_secs(3));
        assert_eq!(
            answered(home.path(), allowed),
            Ok(home.path().join("picture.png"))
        );
        assert_eq!(answered(home.path(), "echo asks"), Err(Failed::Forbidden));
        assert_eq!(answered(home.path(), "echo reads"), Err(Failed::NotCome));
        assert_eq!(answered(home.path(), "true"), Err(Failed::NotCome));
    }

    #[test]
    fn a_big_picture_has_its_own_time_to_be_written() {
        let home = tempfile::tempdir().unwrap();
        let slow = "echo reads; echo got; sleep 3; echo picture.png";
        assert!(answered(home.path(), slow).is_ok());
        let elsewhere = "echo reads; echo got; echo ../picture.png";
        assert_eq!(answered(home.path(), elsewhere), Err(Failed::NotCome));
    }

    #[test]
    fn a_reader_that_ends_halfway_leaves_no_piece_of_a_picture() {
        let home = tempfile::tempdir().unwrap();
        keep(home.path(), "other.png", b"whole").unwrap();
        let halfway = format!(
            "echo reads; echo got; printf half > {}",
            super::super::picture::DRAFT
        );
        assert_eq!(answered(home.path(), &halfway), Err(Failed::NotCome));
        let left: Vec<_> = std::fs::read_dir(home.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["other.png"]);
    }
}
