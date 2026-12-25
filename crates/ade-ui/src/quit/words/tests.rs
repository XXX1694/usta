use super::*;

fn work(working: usize, running: usize, queued: usize) -> Work<'static> {
    Work {
        working,
        left_running: 0,
        running,
        queued,
        is_kept: true,
        runs: &[],
        git: &[],
    }
}

fn warned(working: usize, running: usize, queued: usize) -> Option<String> {
    warning(&work(working, running, queued))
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
        Some("One agent is still working. 2 terminals are still running and will be stopped.")
    );
    assert_eq!(
        warned(2, 3, 0).as_deref(),
        Some("2 agents are still working. 3 terminals are still running and will be stopped.")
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
            "One agent left a command running. One terminal is still running and will be stopped."
        )
    );
    assert_eq!(
        warning(&left(1, 2, 3)).as_deref(),
        Some(
            "One agent is still working. 2 agents left commands running. 3 terminals are still \
             running and will be stopped."
        )
    );
    let told = parting(Why::LogOut, &left(1, 1, 2)).unwrap();
    assert_eq!(told.title, "2 agents stop when you log out");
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
            "One agent is still working. One terminal is still running and will be stopped."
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
            "3 agents stop when you log out".to_owned(),
            "Their conversations and changes are saved. Open Usta again to go on.".to_owned(),
            "Stop and log out"
        )
    );
    assert_eq!(
        asked(Why::Restart, &work(1, 3, 1)),
        (
            "1 agent stops when the Mac restarts".to_owned(),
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
fn the_end_of_the_day_says_what_git_leaves_half_done() {
    let git = |git: &'static [GitWork], running: usize| Work {
        git,
        ..work(running, running, 0)
    };
    assert_eq!(
        asked(Why::LogOut, &git(&[GitWork::Merge], 0)),
        (
            "A merge stops when you log out".to_owned(),
            "It can stay half done. Cancel lets it finish.".to_owned(),
            "Stop and log out"
        )
    );
    let (title, note, _) = asked(Why::Restart, &git(&[GitWork::Commit, GitWork::Push], 0));
    assert_eq!(title, "2 git actions stop when the Mac restarts");
    assert_eq!(note, "They can stay half done. Cancel lets them finish.");
    let (title, note, _) = asked(Why::ShutDown, &git(&[GitWork::Push], 1));
    assert_eq!(title, "1 agent stops when the Mac shuts down");
    assert!(
        note.ends_with("A push is under way and can stay half done."),
        "{note}"
    );
    assert_eq!(parting(Why::LogOut, &git(&[], 0)), None);
}
