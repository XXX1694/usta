use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::program::places_to_look;
use ade_core::{Leash, Program, ProgramError};
use tempfile::TempDir;

use crate::pretend::{Called, Pretend, Says};
use crate::script::script;

const LONG: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_millis(700);
const SOON: Duration = Duration::from_secs(20);

fn sh() -> Program {
    Program::at("/bin/sh").with(&["-c"])
}

fn is_running(process: &str) -> bool {
    let asked = Program::at("/bin/ps").ask(&["-o", "stat=", "-p", process.trim()], LONG);
    let state = asked.unwrap().text();
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}

fn ends(process: &str) -> bool {
    let begun = Instant::now();
    while begun.elapsed() < SOON {
        if !is_running(process) {
            return true;
        }
        thread::sleep(Duration::from_millis(50));
    }
    false
}

fn written(file: &Path) -> String {
    let begun = Instant::now();
    loop {
        let text = fs::read_to_string(file).unwrap_or_default();
        if text.ends_with('\n') || begun.elapsed() > SOON {
            return text;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

fn leaves_two_behind(room: &TempDir) -> (String, PathBuf) {
    let file = room.path().join("processes");
    let script = format!(
        "sleep 600 & echo \"$$ $!\" > '{}'; sleep 600",
        file.display()
    );
    (script, file)
}

#[test]
fn a_pipe_somebody_took_along_does_not_hold_a_tool_for_ever() {
    let begun = Instant::now();
    let said = sh().text(&["printf said; sleep 30 &"], LONG).unwrap();
    assert_eq!(said, "said");
    let wrong = sh().text(&["echo wrong >&2; sleep 30 & exit 3"], LONG);
    assert!(wrong.unwrap_err().to_string().contains("wrong"));
    assert!(begun.elapsed() < SOON);
}

#[test]
fn a_program_that_hangs_ends_with_everything_it_started() {
    let room = TempDir::new().unwrap();
    for program in [sh(), sh().unattended()] {
        let (script, file) = leaves_two_behind(&room);
        let begun = Instant::now();
        let hung = program.text(&[&script], SHORT).unwrap_err();
        assert!(matches!(hung, ProgramError::TimedOut(_)), "{hung}");
        assert!(begun.elapsed() < SOON);
        let left = written(&file);
        let left: Vec<&str> = left.split_whitespace().collect();
        assert_eq!(left.len(), 2);
        assert!(left.iter().all(|process| ends(process)), "{left:?}");
        fs::remove_file(&file).unwrap();
    }
}

#[test]
fn who_took_the_pipe_along_ends_when_nobody_waits_for_them() {
    let room = TempDir::new().unwrap();
    let file = room.path().join("processes");
    let script = format!("sleep 600 & echo $! > '{}'; printf said", file.display());
    let said = sh().unattended().text(&[&script], LONG).unwrap();
    assert_eq!(said, "said");
    assert!(ends(&written(&file)));
}

#[test]
fn a_cut_leash_ends_the_whole_group_and_starts_nothing_more() {
    let room = TempDir::new().unwrap();
    let (script, file) = leaves_two_behind(&room);
    let leash = Leash::default();
    let answer = thread::scope(|scope| {
        let asked = scope.spawn(|| sh().text_on(&leash, &[&script], LONG));
        let left = written(&file);
        leash.cut();
        let answer = asked.join().unwrap();
        assert!(left.split_whitespace().all(ends), "{left}");
        answer
    });
    assert!(matches!(answer, Err(ProgramError::GivenUp(_))));
    fs::remove_file(&file).unwrap();
    let late = sh().text_on(&leash, &[&script], LONG);
    assert!(matches!(late, Err(ProgramError::GivenUp(_))));
    assert!(!file.exists());
}

#[test]
fn a_flood_ends_at_its_bound_and_not_at_the_time_limit() {
    let room = TempDir::new().unwrap();
    let pretend = Pretend::within(room.path());
    let tool = pretend.tool("docker").on(&["logs"], Says::floods()).ready();
    let tool = Program::at(tool).at_most(100_000);
    let begun = Instant::now();
    let answer = tool.ask(&["logs", "db"], LONG).unwrap();
    assert!(begun.elapsed() < SOON);
    assert!(answer.is_cut && !answer.is_good());
    assert_eq!(answer.printed.len(), 100_000);
    let refused = tool.text(&["logs", "db"], LONG).unwrap_err();
    assert!(matches!(refused, ProgramError::TooMuch(_)), "{refused}");

    let short = sh().at_most(4).ask(&["printf 12345"], LONG).unwrap();
    assert!(short.is_cut);
    assert_eq!(short.printed, b"1234");
    let whole = sh().at_most(5).ask(&["printf 12345"], LONG).unwrap();
    assert!(whole.is_good());
}

#[test]
fn nobody_is_there_to_answer_a_question() {
    let asks = "if read answer; then echo asked; else echo nobody; fi; \
                if (exec 3</dev/tty) 2>/dev/null; then echo terminal; fi";
    let said = sh().unattended().text(&[asks], LONG).unwrap();
    assert_eq!(said, "nobody\n");
    let told = sh().unattended().text(&["env"], LONG).unwrap();
    for wanted in [
        "GH_PROMPT_DISABLED=1",
        "GH_NO_UPDATE_NOTIFIER=1",
        "GH_PAGER=cat",
        "GLAB_NO_PROMPT=1",
        "GIT_TERMINAL_PROMPT=0",
        "NO_COLOR=1",
        "LC_ALL=en_US.UTF-8",
    ] {
        assert!(told.lines().any(|line| line == wanted), "{wanted}");
    }
}

#[test]
fn the_exit_code_and_both_voices_are_heard() {
    let answer = sh()
        .ask(&["printf out; printf wrong >&2; exit 4"], LONG)
        .unwrap();
    assert_eq!(answer.code, Some(4));
    assert_eq!(answer.text(), "out");
    assert_eq!(answer.complaint(), "wrong");
    let only_out = sh().ask(&["printf out; exit 1"], LONG).unwrap();
    assert_eq!(only_out.complaint(), "out");
}

#[test]
fn a_folder_that_is_gone_is_not_a_program_that_is_gone() {
    let there = sh().in_folder("/").text(&["pwd"], LONG).unwrap();
    assert_eq!(there, "/\n");
    let gone = sh().in_folder("/nowhere/at-all").text(&["pwd"], LONG);
    let ProgramError::Io(error) = gone.unwrap_err() else {
        panic!("it has no folder to start in");
    };
    assert_eq!(error.kind(), std::io::ErrorKind::NotADirectory);
}

#[test]
fn the_places_of_homebrew_are_looked_into_also_from_the_finder() {
    let from_the_finder = OsStr::new("/usr/bin:/bin:/usr/sbin:/sbin:relative::.");
    let places = places_to_look(&[PathBuf::from("/own")], Some(from_the_finder));
    let at = |place: &str| places.iter().position(|known| known == Path::new(place));
    assert_eq!(at("/own"), Some(0));
    assert_eq!(at("/usr/bin"), Some(1));
    assert!(at("/opt/homebrew/bin") > at("/sbin"));
    assert!(at("/usr/local/bin") > at("/opt/homebrew/bin"));
    assert!(places.iter().all(|place| place.is_absolute()));
    assert!(places_to_look(&[], None).contains(&PathBuf::from("/opt/homebrew/bin")));
}

#[test]
fn what_only_the_shell_of_a_person_knows_reaches_the_program() {
    let room = TempDir::new().unwrap();
    let shell = room.path().join("shell");
    script(
        &shell,
        "echo 'Good morning'\nGH_TOKEN=kept-in-a-profile\nPAGER=less\nexport GH_TOKEN PAGER\n\
         [ \"$1 $2 $3\" = '-l -i -c' ] && eval \"$4\"",
    );
    let pretend = Pretend::within(room.path());
    let knows = "printf '%s %s %s %s' \"$GH_TOKEN\" \"$PAGER\" \"$3\" \"${USTA_ASKS-clean}\"";
    let tool = pretend
        .tool("gh")
        .on(&["pr", "view"], Says::does(knows))
        .ready();
    let gh = Program::at(tool);
    let asked = ["pr", "view", "it's $HOME `here`"];
    let without = gh.clone().unattended().text(&asked, LONG).unwrap();
    assert!(
        without.ends_with(" cat it's $HOME `here` clean"),
        "{without}"
    );
    let with = gh.as_in_the_terminal(&shell).text(&asked, LONG).unwrap();
    assert_eq!(with, "kept-in-a-profile cat it's $HOME `here` clean");
    assert_eq!(pretend.calls().len(), 2);
}

#[test]
fn nothing_that_flows_outlives_the_window() {
    let room = TempDir::new().unwrap();
    let file = room.path().join("process");
    let line = format!("echo $$ > '{}'; exec sleep 600", file.display());
    let flow = Program::at("/bin/sh")
        .flows(&["-c", &line], |_| {})
        .unwrap();
    let begun = Instant::now();
    let written = || fs::read_to_string(&file).unwrap_or_default();
    while !written().ends_with('\n') {
        assert!(begun.elapsed() < LONG);
        thread::sleep(Duration::from_millis(10));
    }
    let process = written().trim().to_owned();
    assert!(is_running(&process));
    ade_core::end_all_flows();
    while is_running(&process) {
        assert!(begun.elapsed() < LONG);
        thread::sleep(Duration::from_millis(10));
    }
    drop(flow);
}

#[test]
fn every_usual_shell_starts_a_program() {
    for shell in ["/bin/zsh", "/bin/bash", "/bin/sh"] {
        let echo = Program::at("/bin/echo").as_in_the_terminal(shell);
        assert_eq!(
            echo.text(&["a b", "c"], LONG).unwrap(),
            "a b c\n",
            "{shell}"
        );
    }
}

#[test]
fn a_pretend_tool_answers_in_turn_and_remembers_what_it_was_asked() {
    let room = TempDir::new().unwrap();
    let pretend = Pretend::within(room.path());
    let tool = pretend
        .tool("gh")
        .on(&["pr", "view"], Says::failed(1, "not yet"))
        .then(Says::printed("it's here"))
        .on(&["api"], Says::silent().after(Duration::from_millis(10)))
        .ready();
    let gh = Program::at(tool);
    let first = gh.ask(&["pr", "view", "42"], LONG).unwrap();
    assert_eq!((first.code, first.complaint()), (Some(1), "not yet".into()));
    for _ in 0..2 {
        assert_eq!(gh.text(&["pr", "view", ""], LONG).unwrap(), "it's here");
    }
    assert_eq!(gh.text(&["api"], LONG).unwrap(), "");
    assert_eq!(gh.ask(&["issue"], LONG).unwrap().code, Some(97));
    let lines = pretend.lines();
    assert_eq!(
        lines,
        [
            "gh pr view 42",
            "gh pr view ",
            "gh pr view ",
            "gh api",
            "gh issue"
        ]
    );
    let hung = pretend
        .tool("claude")
        .on(&["mcp", "list"], Says::hangs())
        .ready();
    let hung = Program::at(hung).ask(&["mcp", "list"], SHORT);
    assert!(matches!(hung, Err(ProgramError::TimedOut(_))));
}

#[test]
fn a_call_that_shows_a_key_or_removes_something_is_known() {
    let called = |line: &str| {
        let mut words = line.split(' ').map(str::to_owned);
        Called {
            name: words.next().unwrap(),
            args: words.collect(),
        }
    };
    for line in [
        "gh auth token",
        "gh auth status --show-token",
        "gh pr merge 42 --admin",
        "gh pr merge 42 --auto --squash",
        "docker inspect db",
        "docker compose -p shop config",
        "docker compose down",
        "docker system prune",
    ] {
        assert!(called(line).is_forbidden(), "{line}");
    }
    for line in [
        "gh auth status",
        "gh pr merge 42 --squash",
        "docker compose config --services",
        "docker compose config --hash *",
        "docker ps -a",
    ] {
        assert!(!called(line).is_forbidden(), "{line}");
    }
}
