use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use super::*;
use crate::Command;

const PATIENCE: Duration = Duration::from_secs(60);
const LOOKS_AGAIN: Duration = Duration::from_millis(5);

#[cfg(target_os = "macos")]
fn can_do_no_more(process: i32) -> bool {
    const LEAVES_OR_HAS_LEFT: [u8; 2] = *b"EZ";
    let told = std::process::Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", &process.to_string()])
        .output();
    told.is_ok_and(|told| {
        let state = told.stdout.trim_ascii();
        state.is_empty() || state.iter().any(|sign| LEAVES_OR_HAS_LEFT.contains(sign))
    })
}

#[cfg(not(target_os = "macos"))]
fn can_do_no_more(process: i32) -> bool {
    let Ok(whom) = libc::id_t::try_from(process) else {
        return false;
    };
    let mut told: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let how = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    let asked = unsafe { libc::waitid(libc::P_PID, whom, &raw mut told, how) };
    asked != 0 || unsafe { told.si_pid() } == process
}

fn until<T>(what: &str, mut found: impl FnMut() -> Option<T>) -> T {
    let begun = Instant::now();
    loop {
        if let Some(found) = found() {
            return found;
        }
        assert!(begun.elapsed() < PATIENCE, "{what}");
        thread::sleep(LOOKS_AGAIN);
    }
}

#[test]
fn what_a_program_said_last_is_shown_though_the_screen_was_held_as_it_ended() {
    let folder = tempfile::tempdir().unwrap();
    let says = folder.path().join("process");
    let script = format!("echo $$ > '{}'; read go; echo served", says.display());
    let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", script.as_str()]));
    let (terminal, mut events) = Terminal::spawn(options).unwrap();
    terminal.term.with(|_| {
        let process = until("the program never began", || {
            fs::read_to_string(&says).ok()?.trim().parse().ok()
        });
        assert!(terminal.send_text("go\n"));
        until("the program never got to its end", || {
            can_do_no_more(process).then_some(())
        });
    });
    until("its end was never told", || {
        matches!(events.try_recv(), Ok(TerminalEvent::Exited(_))).then_some(())
    });
    let shown = terminal.whole_text();
    assert!(shown.contains("served"), "{shown:?}");
}
