use ade_words::{Tongue, here};

use super::*;

fn work(working: usize, running: usize, queued: usize) -> Work<'static> {
    Work {
        working,
        left_running: 0,
        running,
        queued,
        unsaved: 0,
        is_kept: true,
        runs: &[],
        git: &[],
        files: &[],
    }
}

fn warned(working: usize, running: usize, queued: usize) -> Option<String> {
    warning(&work(working, running, queued))
}

#[test]
fn one_session_has_one_conversation_in_every_tongue() {
    for (tongue, one, many) in [
        (Tongue::Russian, "Разговор и", "Разговоры и"),
        (Tongue::English, "Its conversation", "Their conversations"),
    ] {
        let _here = here(tongue);
        let said = saved(&work(1, 0, 0)).unwrap_or_default();
        assert!(said.starts_with(one), "{said}");
        let said = saved(&work(21, 0, 0)).unwrap_or_default();
        assert!(said.starts_with(many), "{said}");
    }
}

#[test]
fn the_warning_counts_what_would_be_stopped() {
    assert_eq!(warned(0, 0, 0), None);
    assert_eq!(warned(3, 0, 0), None);
    assert_eq!(
        warned(0, 1, 0).as_deref(),
        Some("One terminal is still running and will be stopped.")
    );
    assert_eq!(
        warned(1, 2, 0).as_deref(),
        Some("One session is still working. 2 terminals are still running and will be stopped.")
    );
    assert_eq!(
        warned(2, 3, 0).as_deref(),
        Some("2 sessions are still working. 3 terminals are still running and will be stopped.")
    );
    assert_eq!(
        warned(0, 0, 1).as_deref(),
        Some("One queued message will be lost.")
    );
    assert_eq!(
        warned(0, 1, 2).as_deref(),
        Some("One terminal is still running and will be stopped. 2 queued messages will be lost.")
    );
}

#[test]
fn a_command_left_running_is_no_agent_at_work() {
    let left = |working: usize, left_running: usize, running: usize| Work {
        left_running,
        ..work(working, running, 0)
    };
    assert_eq!(
        warning(&left(0, 1, 1)).as_deref(),
        Some(
            "One session left a command running. One terminal is still running and will be stopped."
        )
    );
    assert_eq!(
        warning(&left(1, 2, 3)).as_deref(),
        Some(
            "One session is still working. 2 sessions left commands running. 3 terminals are still \
             running and will be stopped."
        )
    );
    let told = parting(Why::LogOut, &left(1, 1, 2)).unwrap();
    assert_eq!(told.title, "2 sessions stop when you log out");
}

#[test]
fn the_warning_names_the_scenario_that_plays() {
    let playing = |running: usize, runs: &'static [&'static str]| {
        let work = Work {
            runs,
            ..work(0, running, 0)
        };
        warning(&work).unwrap_or_default()
    };
    assert_eq!(
        playing(0, &["Sign in"]),
        "The scenario \u{201c}Sign in\u{201d} is still running. Usta stops it and gives \
         the devices their settings back first."
    );
    let both = playing(1, &["Sign in", "Pay"]);
    assert!(both.starts_with("One terminal"), "{both}");
    assert!(
        both.contains("2 scenarios are still running. Usta stops them"),
        "{both}"
    );
}

fn asked(why: Why, work: &Work<'_>) -> (String, String, &'static str) {
    let parting = parting(why, work).unwrap();
    (parting.title, parting.note, parting.answer)
}

#[test]
fn quitting_and_the_dock_ask_the_same() {
    assert_eq!(
        asked(Why::Asked, &work(1, 1, 0)),
        (
            "Quit Usta?".to_owned(),
            "One session is still working. One terminal is still running and will be stopped."
                .to_owned(),
            "Quit Usta"
        )
    );
}

#[test]
fn the_end_of_the_day_says_who_stops_and_what_stays() {
    assert_eq!(
        asked(Why::LogOut, &work(3, 3, 0)),
        (
            "3 sessions stop when you log out".to_owned(),
            "Their conversations and changes are saved. Open Usta again to go on.".to_owned(),
            "Stop and log out"
        )
    );
    assert_eq!(
        asked(Why::Restart, &work(1, 3, 1)),
        (
            "1 session stops when the Mac restarts".to_owned(),
            "Its conversation and changes are saved. Open Usta again to go on. \
             2 more terminals stop too. One queued message will be lost."
                .to_owned(),
            "Stop and restart"
        )
    );
    assert_eq!(
        asked(Why::ShutDown, &work(0, 1, 0)),
        (
            "1 terminal stops when the Mac shuts down".to_owned(),
            "What runs in it ends.".to_owned(),
            "Stop and shut down"
        )
    );
    assert_eq!(
        asked(Why::LogOut, &work(0, 0, 2)).0,
        "2 queued messages are lost when you log out"
    );
    let playing = Work {
        runs: &["Sign in"],
        ..work(0, 0, 0)
    };
    assert_eq!(
        asked(Why::LogOut, &playing).0,
        "1 scenario stops when you log out"
    );
}

#[test]
fn nobody_works_and_nobody_asks() {
    for why in [Why::Asked, Why::LogOut, Why::Restart, Why::ShutDown] {
        assert_eq!(parting(why, &work(0, 0, 0)), None);
    }
}

#[test]
fn nothing_is_promised_while_nothing_is_kept() {
    let lost = Work {
        is_kept: false,
        ..work(2, 2, 0)
    };
    let (_, note, _) = asked(Why::LogOut, &lost);
    assert!(!note.contains("saved. Open Usta"), "{note}");
}

#[test]
fn lines_the_disk_has_not_taken_are_named_even_when_nobody_works() {
    let unsaved = |unsaved: usize, running: usize| Work {
        unsaved,
        ..work(running, running, 0)
    };
    assert_eq!(
        warning(&unsaved(1, 0)).as_deref(),
        Some("One line of your chats is not saved yet and may be lost.")
    );
    let (title, note, _) = asked(Why::LogOut, &unsaved(40, 0));
    assert_eq!(title, "40 lines of your chats are not saved yet");
    assert_eq!(
        note,
        "They may be lost when you log out. Cancel leaves the disk time."
    );
    let (title, note, _) = asked(Why::Restart, &unsaved(40, 1));
    assert_eq!(title, "1 session stops when the Mac restarts");
    assert!(!note.contains("changes are saved"), "{note}");
    assert!(
        note.contains("40 lines of your chats are not saved yet and may be lost."),
        "{note}"
    );
}

#[test]
fn a_text_that_nothing_keeps_is_named() {
    let files = [".env".to_owned(), "total.dart".to_owned()];
    let typed = |count: usize, running: usize| Work {
        files: &files[..count],
        ..work(running, running, 0)
    };
    let (title, note, _) = asked(Why::LogOut, &typed(1, 0));
    assert_eq!(title, "Unsaved changes in .env are lost when you log out");
    assert_eq!(note, "Cancel lets you save them.");
    let (title, note, _) = asked(Why::Restart, &typed(2, 0));
    assert_eq!(
        title,
        "Unsaved changes in 2 files are lost when the Mac restarts"
    );
    assert_eq!(note, "Cancel lets you save them.");
    let (title, note, _) = asked(Why::ShutDown, &typed(1, 1));
    assert_eq!(title, "1 session stops when the Mac shuts down");
    assert!(
        note.ends_with("Unsaved changes in .env will be lost."),
        "{note}"
    );
    let with_lines = Work {
        unsaved: 3,
        queued: 1,
        ..typed(1, 0)
    };
    let (_, note, _) = asked(Why::LogOut, &with_lines);
    assert_eq!(
        note,
        "Cancel lets you save them. 3 lines of your chats are not saved yet and may be lost. \
         One queued message will be lost."
    );
    assert_eq!(
        warning(&typed(2, 1)).as_deref(),
        Some(
            "One session is still working. One terminal is still running and will be stopped. \
             Unsaved changes in 2 files will be lost."
        )
    );
}
