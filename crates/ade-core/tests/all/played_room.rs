use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::own_process::ran_in_its_own_process;
use crate::played::{DRAWS, HANGS, SAYS_ITS_SCENES, SYSTEM, Stage, answered, root, said};
use crate::script::{known_to_macos, script};
use crate::walked::Yard;

const LOOKS_AGAIN: Duration = Duration::from_millis(20);
const AT_MOST: Duration = Duration::from_secs(60);
const STOPS: [(&str, i32); 3] = [
    ("HUP", libc::SIGHUP),
    ("INT", libc::SIGINT),
    ("TERM", libc::SIGTERM),
];
const ENDED_BY_A_STOP: i32 = 128;
const A_STOP_COMES_WITHIN: &str = "30";
const SAYS_WHO_COMMITS: &str =
    r#"(cd "$HOME" && git config user.name && git config user.email) > "$0.who""#;

fn comes(what: &str, is_there: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_there() {
        assert!(begun.elapsed() < AT_MOST, "{what} never came");
        thread::sleep(LOOKS_AGAIN);
    }
}

fn lives(pid: &str) -> bool {
    let mut asked = Command::new("ps");
    let told = asked.args(["-o", "stat=", "-p", pid]).output().unwrap();
    let state = String::from_utf8_lossy(&told.stdout);
    told.status.success() && !state.trim_start().starts_with('Z')
}

fn sends(signal: &str, pid: &str) {
    let sent = Command::new("kill")
        .args([&format!("-{signal}"), pid])
        .output()
        .unwrap();
    assert!(sent.status.success(), "{sent:?}");
}

fn hears_a_stop_whoever_started_the_tests(play: &mut Command) -> &mut Command {
    ade_core::ready_to_fork();
    unsafe {
        play.pre_exec(|| {
            for (_, stop) in STOPS {
                if libc::signal(stop, libc::SIG_DFL) == libc::SIG_ERR {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(())
        })
    }
}

struct Hanging {
    stage: Stage,
    play: Child,
    usta: String,
    room: PathBuf,
}

impl Hanging {
    fn with_patience(seconds: &str) -> Self {
        let stage = Stage::whose_usta(HANGS);
        let mut play = stage.asks(&["scene", "home", "--patience", seconds]);
        let play = play.stdout(Stdio::piped()).stderr(Stdio::piped());
        let play = hears_a_stop_whoever_started_the_tests(play);
        let play = play.spawn().unwrap();
        comes("the program", || !stage.read("room").trim().is_empty());
        let usta = stage.read("pid").trim().to_owned();
        let room = stage.read("room");
        let room = Path::new(room.trim()).parent().unwrap().to_owned();
        assert!(lives(&usta) && room.exists());
        Self {
            stage,
            play,
            usta,
            room,
        }
    }

    fn stopped_by(self, signal: &str) -> (Output, String, PathBuf, Stage) {
        sends(signal, &self.play.id().to_string());
        let told = self.play.wait_with_output().unwrap();
        (told, self.usta, self.room, self.stage)
    }
}

fn left_behind(usta: &str, room: &Path) -> (bool, bool) {
    let left = (lives(usta), room.exists());
    if left.0 {
        sends("KILL", usta);
    }
    if left.1 {
        fs::remove_dir_all(room).unwrap();
    }
    left
}

fn every_stop_ends_the_program_and_removes_the_room() {
    for (signal, number) in STOPS {
        let hanging = Hanging::with_patience(A_STOP_COMES_WITHIN);
        let (told, usta, room, _stage) = hanging.stopped_by(signal);
        let (outlived, stayed) = left_behind(&usta, &room);
        let code = Some(ENDED_BY_A_STOP + number);
        assert_eq!(told.status.code(), code, "{signal}: {}", said(&told));
        assert!(!said(&told).contains("Traceback"), "{}", said(&told));
        assert!(!outlived, "the program outlived a {signal}");
        assert!(!stayed, "a {signal} left {}", room.display());
    }
}

#[test]
fn a_stop_from_outside_ends_the_program_it_started_and_removes_the_room() {
    every_stop_ends_the_program_and_removes_the_room();
}

#[test]
fn a_stop_is_heard_whatever_the_one_who_started_the_tests_ignores() {
    if ran_in_its_own_process() {
        return;
    }
    for (signal, number) in STOPS {
        let before = unsafe { libc::signal(number, libc::SIG_IGN) };
        assert_ne!(before, libc::SIG_ERR, "{signal}");
    }
    every_stop_ends_the_program_and_removes_the_room();
}

#[test]
fn a_program_whose_remote_was_killed_ends_by_itself_soon_after_the_patience() {
    let (told, usta, room, _stage) = Hanging::with_patience("2").stopped_by("KILL");
    assert_eq!(told.status.code(), None, "{told:?}");
    let begun = Instant::now();
    while lives(&usta) && begun.elapsed() < AT_MOST {
        thread::sleep(LOOKS_AGAIN);
    }
    let (outlived, _) = left_behind(&usta, &room);
    assert!(!outlived, "nobody was left to end the program");
}

#[test]
fn the_stage_gets_a_path_written_for_it_and_never_the_one_of_the_caller() {
    let stage = Stage::whose_usta(DRAWS);
    let of_the_caller = stage.room.path().join("of-the-caller");
    script(&of_the_caller.join("claude"), "exit 0");
    let path = std::env::var("PATH").unwrap();
    let path = format!("{}:{path}", of_the_caller.display());
    answered(
        &stage
            .asks(&["scene", "home"])
            .env("PATH", &path)
            .output()
            .unwrap(),
    );
    assert_eq!(stage.saw()["PATH"], SYSTEM);
    let editor = stage
        .asks(&["feature", "editor"])
        .env("PATH", &path)
        .output();
    answered(&editor.unwrap());
    let saw = stage.saw();
    assert_eq!(saw["PATH"], format!("{}/.local/bin:{SYSTEM}", saw["HOME"]));
}

#[test]
fn the_room_has_somebody_who_commits_whoever_the_caller_is() {
    let stage = Stage::whose_usta(&format!("{SAYS_WHO_COMMITS}\n{DRAWS}"));
    for asked in [["scene", "home"], ["feature", "editor"]] {
        answered(&stage.plays(&asked));
        assert_eq!(stage.read("who"), "Ada\nada@example.invalid\n", "{asked:?}");
    }
}

#[test]
fn a_film_gets_more_patience_than_a_picture_and_a_patience_asked_for_is_kept() {
    let asks = "import stage; print(stage.patience_of(None, False), stage.patience_of(None, True), \
                stage.patience_of(7, True))";
    let told = Command::new("python3")
        .args(["-B", "-c", asks])
        .current_dir(root().join("scripts/played"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "120 300 7\n",
        "{told:?}"
    );
}

const STOPPED_WHILE_IT_STARTS: &str = r#"
import os, signal, subprocess, sys, tempfile
from pathlib import Path
import stage

class StoppedHalfway(subprocess.Popen):
    def __init__(self, *asked, **more):
        super().__init__(*asked, **more)
        StoppedHalfway.begun = self.pid
        os.kill(os.getpid(), signal.SIGTERM)

def stopped(by, _):
    sys.exit(128 + by)

signal.signal(signal.SIGTERM, stopped)
stage.subprocess.Popen = StoppedHalfway
told = Path(tempfile.mkdtemp()) / "told"
try:
    stage.started(Path("/bin/sleep"), ["60"], {}, told, 5, told)
except SystemExit as stop:
    print("the command ends with", stop.code)
try:
    os.kill(StoppedHalfway.begun, signal.SIGKILL)
    os.waitpid(StoppedHalfway.begun, 0)
    print("the program was left running")
except ProcessLookupError:
    print("the program was ended")
"#;

#[test]
fn a_stop_that_comes_while_the_program_is_being_started_still_ends_it() {
    let told = Command::new("python3")
        .args(["-B", "-c", STOPPED_WHILE_IT_STARTS])
        .current_dir(root().join("scripts/played"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&told.stdout);
    let ended = "the command ends with 143\nthe program was ended\n";
    assert_eq!(said, ended, "{told:?}");
}

fn a_usta_that_says(who: &str) -> PathBuf {
    let draws = r#"sed -n 's/^screenshot //p' "$USTA_SCRIPT" | while read -r to; do
  printf '\211PNG\r\n\032\n' > "$to"
done
echo '{"ok":true}'"#;
    let text = format!("#!/bin/sh\n{SAYS_ITS_SCENES}\necho '{who}' > \"$0.who\"\n{draws}\n");
    known_to_macos("usta-of-a-day", &text)
}

#[test]
fn the_program_the_remote_keeps_is_laid_anew_when_cargo_built_another() {
    let yard = Yard::with_a_change();
    let built = yard.path("target/debug/ade-ui");
    fs::remove_file(yard.path("target/play/ade-ui")).unwrap();
    for who in ["the first", "the second, built a little later"] {
        fs::remove_file(&built).unwrap();
        symlink(a_usta_that_says(who), &built).unwrap();
        let asked = ["scene", "home", "--as-it-is", "--out", "out"];
        let told = yard.runs("scripts/play.sh", &asked);
        assert!(told.status.success(), "{told:?}");
        let played = fs::read_to_string(yard.path("target/play/ade-ui.who")).unwrap();
        assert_eq!(played.trim(), who);
    }
}
