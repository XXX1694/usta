use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use super::Failed;

pub const DOOR: &str = "--read-pasteboard";
pub const LIMIT: Duration = Duration::from_secs(2);
const TO_START: Duration = Duration::from_secs(10);
const READS: &str = "reads";
const NAME: &str = "picture";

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
    let mut reader = Command::new(program)
        .arg(DOOR)
        .args([&board.name, &board.written.to_string()])
        .arg(&board.folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Failed::NotCome)?;
    let answer = match reader.stdout.take() {
        Some(told) => hear(told, &board.folder),
        None => Err(Failed::NotCome),
    };
    ends(&mut reader);
    answer
}

fn hear(told: ChildStdout, folder: &Path) -> Result<PathBuf, Failed> {
    let lines = lines_of(told);
    match lines.recv_timeout(TO_START) {
        Ok(line) if line == READS => {}
        _ => return Err(Failed::NotCome),
    }
    let name = lines.recv_timeout(LIMIT).map_err(|_| Failed::Silent)?;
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
    say(READS)?;
    let Some((kind, bytes)) = picture_on(board) else {
        return Ok(());
    };
    std::fs::create_dir_all(&board.folder)?;
    let name = format!("{NAME}.{kind}");
    std::fs::write(board.folder.join(&name), bytes)?;
    say(&name)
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
