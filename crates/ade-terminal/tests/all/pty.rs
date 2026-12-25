#![cfg(unix)]

use std::time::{Duration, Instant};

use ade_terminal::input::{Key, KeyPress, Mods};
use ade_terminal::{
    Command, GridSize, Rgb, Snapshot, SpawnOptions, Terminal, TerminalError, TerminalEvent,
};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::script::script;

const PATIENCE: Duration = Duration::from_secs(60);
const BEFORE_THE_HELPER_ENDS: Duration = Duration::from_secs(25);

fn sh(script: &str) -> SpawnOptions {
    SpawnOptions::new(Command::new("/bin/sh", ["-c", script])).with_size(GridSize::new(200, 30))
}

async fn until(
    terminal: &Terminal,
    events: &mut UnboundedReceiver<TerminalEvent>,
    mut done: impl FnMut(&Snapshot, &[TerminalEvent]) -> bool,
) -> (Snapshot, Vec<TerminalEvent>) {
    let deadline = Instant::now() + PATIENCE;
    let mut seen = Vec::new();
    loop {
        let snapshot = terminal.snapshot();
        if done(&snapshot, &seen) {
            return (snapshot, seen);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        match tokio::time::timeout(left, events.recv()).await {
            Ok(Some(event)) => seen.push(event),
            _ => panic!(
                "the terminal never got there; events: {seen:?}; screen:\n{}",
                snapshot.text()
            ),
        }
    }
}

fn exit_code(events: &[TerminalEvent]) -> Option<Option<i32>> {
    events.iter().find_map(|event| match event {
        TerminalEvent::Exited(code) => Some(*code),
        _ => None,
    })
}

#[tokio::test]
async fn a_program_prints_into_the_grid_and_reports_its_exit_code() {
    let (terminal, mut events) =
        Terminal::spawn(sh("printf 'hello from the pty'; exit 3")).unwrap();

    let (snapshot, seen) = until(&terminal, &mut events, |snapshot, seen| {
        exit_code(seen).is_some() && snapshot.text().contains("hello from the pty")
    })
    .await;

    assert_eq!(exit_code(&seen), Some(Some(3)));
    assert_eq!(snapshot.row_text(0), "hello from the pty");
    assert!(seen.contains(&TerminalEvent::Wakeup));
    assert!(terminal.has_exited());
    assert!(!terminal.send_text("too late"));
}

#[tokio::test]
async fn typed_text_and_keys_reach_the_program() {
    let (terminal, mut events) = Terminal::spawn(sh(
        "read first; echo \"got:$first\"; read second; echo \"then:$second\"",
    ))
    .unwrap();

    assert!(terminal.send_text("ping"));
    assert!(terminal.key(&KeyPress::new(Key::Enter, Mods::NONE)));
    until(&terminal, &mut events, |snapshot, _| {
        snapshot.text().contains("got:ping")
    })
    .await;

    assert!(terminal.paste("pasted words"));
    assert!(terminal.key(&KeyPress::new(Key::Enter, Mods::NONE)));
    let (_, seen) = until(&terminal, &mut events, |snapshot, seen| {
        snapshot.text().contains("then:pasted words") && exit_code(seen).is_some()
    })
    .await;
    assert_eq!(exit_code(&seen), Some(Some(0)));
}

#[tokio::test]
async fn the_program_sees_the_size_and_follows_a_resize() {
    let options = sh("stty size; read go; stty size").with_size(GridSize::new(100, 30));
    let (terminal, mut events) = Terminal::spawn(options).unwrap();
    until(&terminal, &mut events, |snapshot, _| {
        snapshot.row_text(0) == "30 100"
    })
    .await;

    terminal.resize(GridSize::new(120, 40));
    assert_eq!(terminal.size(), GridSize::new(120, 40));
    assert_eq!(terminal.snapshot().columns, 120);
    terminal.send_text("\r");
    until(&terminal, &mut events, |snapshot, _| {
        snapshot.text().contains("40 120")
    })
    .await;
}

#[tokio::test]
async fn the_program_starts_in_the_directory_with_a_terminal_environment() {
    let directory = tempfile::tempdir().unwrap();
    let real = std::fs::canonicalize(directory.path()).unwrap();
    let script = "pwd -P; echo \"$TERM/$COLORTERM/$TERM_PROGRAM/$EXTRA\"; \
                  echo \"host=${ALACRITTY_WINDOW_ID:-none} agent=${CLAUDECODE:-none}\"; \
                  test -t 0 && echo interactive";
    let options = sh(script)
        .in_directory(directory.path())
        .with_env("EXTRA", "42");
    let (terminal, mut events) = Terminal::spawn(options).unwrap();

    let (snapshot, _) = until(&terminal, &mut events, |_, seen| exit_code(seen).is_some()).await;

    assert_eq!(snapshot.row_text(0), real.to_string_lossy());
    assert_eq!(snapshot.row_text(1), "xterm-256color/truecolor/Usta/42");
    assert_eq!(snapshot.row_text(2), "host=none agent=none");
    assert_eq!(snapshot.row_text(3), "interactive");
}

#[tokio::test]
async fn a_command_line_runs_through_a_login_shell() {
    let command = Command::in_login_shell("/bin/sh", "echo marker-$((6 * 7))");
    assert_eq!(command.args[..3], ["-l", "-i", "-c"]);
    let (terminal, mut events) =
        Terminal::spawn(SpawnOptions::new(command).with_size(GridSize::new(120, 30))).unwrap();

    let (snapshot, seen) = until(&terminal, &mut events, |snapshot, seen| {
        exit_code(seen).is_some() && snapshot.text().contains("marker-42")
    })
    .await;
    assert_eq!(exit_code(&seen), Some(Some(0)));
    assert!(snapshot.text().contains("marker-42"));
}

#[tokio::test]
async fn a_program_that_cannot_start_reports_a_failed_exit() {
    let options = SpawnOptions::new(Command::new("/nonexistent/usta-missing-program", [""; 0]));
    let (terminal, mut events) = Terminal::spawn(options).unwrap();

    let (_, seen) = until(&terminal, &mut events, |_, seen| exit_code(seen).is_some()).await;
    assert_eq!(exit_code(&seen), Some(Some(127)));
}

#[tokio::test]
async fn a_missing_directory_is_refused_before_anything_starts() {
    let options = sh("true").in_directory("/nonexistent/usta-missing-directory");
    match Terminal::spawn(options) {
        Err(TerminalError::MissingDirectory(path)) => {
            assert_eq!(
                path.to_string_lossy(),
                "/nonexistent/usta-missing-directory"
            );
        }
        Err(other) => panic!("expected a missing directory, got {other}"),
        Ok(_) => panic!("expected a missing directory, got a terminal"),
    }
}

#[tokio::test]
async fn dropping_the_terminal_ends_the_program() {
    let (terminal, mut events) = Terminal::spawn(sh("echo pid=$$; exec sleep 60")).unwrap();
    let (snapshot, _) = until(&terminal, &mut events, |snapshot, _| {
        snapshot.row_text(0).starts_with("pid=")
    })
    .await;
    let pid = snapshot.row_text(0).trim_start_matches("pid=").to_owned();
    assert!(alive(&pid));

    drop(terminal);
    let deadline = Instant::now() + PATIENCE;
    while alive(&pid) {
        assert!(
            Instant::now() < deadline,
            "process {pid} outlived its terminal"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(events.recv().await.is_none() || !alive(&pid));
}

fn alive(pid: &str) -> bool {
    std::process::Command::new("/bin/kill")
        .args(["-0", pid])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[test]
fn session_variables_are_stripped_with_env() {
    let command = Command::login_shell("/bin/zsh")
        .without_variables(&["CLAUDECODE".to_owned(), "CLAUDE_PID".to_owned()]);
    assert_eq!(command.program, "/usr/bin/env");
    assert_eq!(
        command.args,
        ["-u", "CLAUDECODE", "-u", "CLAUDE_PID", "/bin/zsh", "-l"]
    );
    let untouched = Command::login_shell("/bin/zsh").without_variables(&[]);
    assert_eq!(untouched, Command::login_shell("/bin/zsh"));
    assert_eq!(
        Command::in_login_shell("/bin/zsh", "exec claude --permission-mode plan").display(),
        "/bin/zsh -l -i -c 'exec claude --permission-mode plan'"
    );
    assert_eq!(ade_terminal::quote("it's"), "'it'\\''s'");
    assert_eq!(ade_terminal::quote(""), "''");
}

#[tokio::test]
async fn a_variable_given_to_a_terminal_reaches_its_program() {
    let options = sh("printf '%s' \"window:$WINDOWID.\"").with_env("WINDOWID", "7");
    let (terminal, mut events) = Terminal::spawn(options).unwrap();
    until(&terminal, &mut events, |snapshot, _| {
        snapshot.text().contains("window:7.")
    })
    .await;
}

fn stand_in_shell(folder: &std::path::Path, does: &str) -> String {
    let path = folder.join("shell");
    script(&path, does);
    path.to_string_lossy().into_owned()
}

#[test]
fn a_login_shell_answers_a_question_line_by_line() {
    let question = "command -v sh >/dev/null && echo has:sh; \
                    command -v usta-no-such-program >/dev/null && echo has:nothing; \
                    printf '  2.1.353 (Claude Code) '";
    let answer = ade_terminal::ask("/bin/sh", question, PATIENCE).unwrap();
    assert!(answer.finished);
    assert_eq!(answer.lines, ["has:sh", "2.1.353 (Claude Code)"]);
    assert!(ade_terminal::ask("/usta/no/such/shell", "echo", PATIENCE).is_err());
}

const GIVES_UP_AFTER: Duration = Duration::from_millis(300);

fn how_long_a_silent_shell_is_asked() -> Duration {
    let folder = tempfile::tempdir().unwrap();
    let shell = stand_in_shell(folder.path(), "sleep 30");
    let started = Instant::now();
    let answer = ade_terminal::ask(&shell, "echo here", GIVES_UP_AFTER).unwrap();
    assert_eq!(answer, ade_terminal::Answer::default());
    started.elapsed()
}

#[test]
fn a_shell_that_never_answers_is_given_up_on() {
    let took = how_long_a_silent_shell_is_asked();
    assert!(took >= GIVES_UP_AFTER, "{took:?}");
    assert!(took < BEFORE_THE_HELPER_ENDS, "{took:?}");
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_silent_shell_is_given_up_on_within_two_seconds() {
    let took = how_long_a_silent_shell_is_asked();
    assert!(took < Duration::from_secs(2), "{took:?}");
}

fn started_once(shell: &str) {
    use std::io::BufRead;

    let mut child = std::process::Command::new(shell)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut said)
        .unwrap();
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn what_a_slow_shell_said_in_time_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    let shell = stand_in_shell(folder.path(), "echo here\nsleep 30");
    started_once(&shell);
    let answer = ade_terminal::ask(&shell, "echo late", Duration::from_secs(2)).unwrap();
    assert!(!answer.finished);
    assert_eq!(answer.lines, ["here"]);
}

fn how_long_a_shell_with_a_helper_takes() -> Duration {
    let folder = tempfile::tempdir().unwrap();
    let shell = stand_in_shell(folder.path(), "sleep 30 &\nexec /bin/sh -c \"$4\"");
    let started = Instant::now();
    let answer = ade_terminal::ask(&shell, "echo here", PATIENCE).unwrap();
    assert!(answer.finished);
    assert_eq!(answer.lines, ["here"]);
    started.elapsed()
}

#[test]
fn a_shell_whose_startup_leaves_a_helper_running_still_answers() {
    let took = how_long_a_shell_with_a_helper_takes();
    assert!(took < BEFORE_THE_HELPER_ENDS, "{took:?}");
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_helper_of_the_shell_holds_the_answer_no_five_seconds() {
    let took = how_long_a_shell_with_a_helper_takes();
    assert!(took < Duration::from_secs(5), "{took:?}");
}

#[test]
fn letters_no_one_can_read_do_not_end_the_answer() {
    let answer = ade_terminal::ask("/bin/sh", "printf '\\377\\n'; echo here", PATIENCE).unwrap();
    assert!(answer.finished);
    assert_eq!(answer.lines.last().map(String::as_str), Some("here"));
}

#[tokio::test]
async fn new_colours_do_not_swallow_the_next_word_of_a_program() {
    let options = sh("printf first; read x; printf second; read y");
    let mut palette = options.palette;
    let (terminal, mut events) = Terminal::spawn(options).unwrap();
    until(&terminal, &mut events, |snapshot, _| {
        snapshot.text().contains("first")
    })
    .await;
    while events.try_recv().is_ok() {}
    palette.background = Rgb::new(1, 2, 3);
    terminal.set_palette(palette);
    assert!(events.try_recv().is_err(), "the program said nothing");
    terminal.send_text("\r");
    let woken = tokio::time::timeout(PATIENCE, events.recv()).await;
    assert_eq!(woken.unwrap(), Some(TerminalEvent::Wakeup));
}
