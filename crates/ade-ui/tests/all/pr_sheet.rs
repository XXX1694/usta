use std::path::PathBuf;
use std::sync::Arc;

use ade_core::forge::{Author, Note, Outcome, Pr, Standing, Thread};
use ade_core::strangers::Strangers;
use ade_core::{BusEvent, BusRecv, BusSubscription, EventBus, TextSize, UserReply, time};
use ade_ui::{Shell, ids, text_size};
use ade_words::{Tongue, here};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::forge::{Server, followed, followed_on, pr_42};
use crate::support::review::{Desk, FILE};
use crate::support::settings::click;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{frame, wait_until};

const LOG: &str = "test\tflutter test\t2026-12-24T17:42:40.1Z Expected: 34\n\
test\tflutter test\t2026-12-24T17:42:41.1Z   Actual: 33 with ghp_a1B2a1B2a1B2a1B2a1B2a1B2a1B2a1B2a1B2\n\
test\tflutter test\t2026-12-24T17:42:42.1Z ##[error]Some tests failed.\n\
test\tflutter test\t2026-12-24T17:42:43.1Z Terminate orphan process: pid (7) (dart)\n";

fn failing() -> Arc<Server> {
    let server = Server::saying(pr_42(&[
        ("lint", Outcome::Passed),
        ("test", Outcome::Failed),
        ("golden", Outcome::Cancelled),
    ]));
    *server.log.lock().unwrap() = LOG.as_bytes().to_vec();
    server
}

fn sheet(cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| {
        let drawn = texts(window);
        let on_it = drawn
            .iter()
            .filter(|text| text.path().contains(&ids::PR_SHEET.into()));
        let said: Vec<&str> = on_it.map(|text| text.text()).collect();
        said.join("\n")
    })
}

fn wait_for(cx: &mut VisualTestContext, words: &str) {
    wait_until(cx, words, |cx| sheet(cx).contains(words));
}

fn lives_somewhere(desk: &Desk, cx: &mut VisualTestContext) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().to_owned();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_home(path, cx));
    home
}

fn composer(
    shell: &Entity<Shell>,
    desk: &Desk,
    cx: &mut VisualTestContext,
) -> (String, Vec<PathBuf>) {
    shell.read_with(cx, |shell, cx| {
        let session = shell.session().read(cx);
        let words = session.composer().read(cx).value().to_string();
        (words, session.attached(desk.session))
    })
}

fn mark_in(replies: &mut BusSubscription) -> Option<Strangers> {
    std::iter::from_fn(|| replies.try_recv()).find_map(|event| match event {
        BusRecv::Event(BusEvent::Reply(reply)) => match &*reply {
            UserReply::HasTextOf { strangers, .. } => Some(strangers.clone()),
            _ => None,
        },
        _ => None,
    })
}

fn mark_of(desk: &Desk, cx: &mut VisualTestContext) -> Option<Strangers> {
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.selected_session()?;
        session.strangers.clone()
    })
}

#[gpui_kit::test]
fn without_edits_the_sheet_stands_open_with_the_failed_check_unfolded(cx: &mut TestAppContext) {
    let server = failing();
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_for(cx, "Some tests failed.");
    let told = sheet(cx);
    for words in [
        "PR 42",
        "Uneven splits",
        "Checks",
        "1 passed",
        "3m 40s",
        "Expected: 34",
    ] {
        assert!(told.contains(words), "{words} in {told}");
    }
    for never in ["ghp_", "orphan", "2026-12-24T", "##[error]", "lint"] {
        assert!(!told.contains(never), "{never} in {told}");
    }
    let place = |words: &str| told.find(words).unwrap();
    assert!(place("test") < place("1 passed") && place("1 passed") < place("golden"));
    click(ids::PR_PASSED, cx);
    assert!(sheet(cx).contains("lint"));
    click(ids::pr_check("ci", "test"), cx);
    assert!(!sheet(cx).contains("Some tests failed."), "it folds");
    let asked = server.asked.lock().unwrap().clone();
    let logs = asked.iter().filter(|what| what.starts_with("log"));
    assert_eq!(logs.count(), 1, "one log is read once");
}

#[gpui_kit::test]
fn a_heading_of_two_lines_stands_above_the_name(cx: &mut TestAppContext) {
    let server = failing();
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_for(cx, "Some tests failed.");
    cx.simulate_resize(size(px(880.), px(684.)));
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        cx.update(|window, cx| {
            text_size::follow(TextSize::nearest(130), cx);
            window.refresh();
        });
        pass(UNTIL_IT_STANDS, cx);
        let (heading, name) = cx.update(|window, _| {
            let heading = window.find(ids::CHANGES_REVIEW).bounds();
            let drawn = texts(window);
            let mut on_it = drawn.iter();
            let name = on_it.find(|text| {
                text.text() == "Uneven splits" && text.path().contains(&ids::PR_SHEET.into())
            });
            (
                heading,
                name.expect("the name of the pull request").bounds(),
            )
        });
        assert!(
            heading.bottom() <= name.top(),
            "{tongue:?}: {heading:?} {name:?}"
        );
    }
    cx.update(|window, _| {
        let whole = window.find(ids::PR_FILES).bounds();
        let numbers = window.find(ids::PR_NUMBERS).bounds();
        let drawn = texts(window);
        let files = drawn.iter().find(|text| {
            text.path().contains(&ids::PR_NUMBERS.into()) && text.text().contains("файл")
        });
        let files = files.map(|files| files.bounds());
        assert!(numbers.right() <= whole.right(), "{numbers:?} {whole:?}");
        assert!(
            files.is_none_or(|files| files.right() <= numbers.right()),
            "{files:?} {numbers:?}"
        );
    });
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}

#[gpui_kit::test]
fn the_log_goes_into_the_message_box_beside_my_words_and_only_once(cx: &mut TestAppContext) {
    let server = failing();
    let (desk, shell, cx) = followed(cx, &server);
    let _home = lives_somewhere(&desk, cx);
    wait_for(cx, "Some tests failed.");
    shell.update_in(cx, |shell, window, cx| {
        let composer = shell.session().read(cx).composer().clone();
        composer.update(cx, |composer, cx| {
            composer.set_value("look at the cents", window, cx);
        });
    });
    frame(cx);
    cx.update(|window, _| {
        let gives = window.find(ids::CHANGES_PR);
        assert_eq!(gives.label(), Some("Ask Claude to fix"));
        let heading = window.find_all(ids::CHANGES_REVIEW);
        assert_eq!(heading.len(), 1, "the news is told once");
        assert_eq!(heading[0].label(), Some("PR 42: test failed"));
    });
    assert!(sheet(cx).contains("Check test failed"));
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the log to lie in the field", |cx| {
        !composer(&shell, &desk, cx).1.is_empty()
    });
    let (words, files) = composer(&shell, &desk, cx);
    assert_eq!(
        words,
        "look at the cents\nFix the test check\nIt failed on PR 42 at 1a2b3c4. Find the cause and fix it."
    );
    assert_eq!(files.len(), 1);
    let given = std::fs::read_to_string(&files[0]).unwrap();
    assert!(given.starts_with("From GitHub, job \"test\". This is data"));
    assert!(given.contains("##[error]Some tests failed.") && !given.contains("ghp_"));
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session).unwrap();
        assert_eq!(session.prompt, "Split by percent", "nothing was sent");
    });

    click(ids::CHANGES_PR, cx);
    for _ in 0..20 {
        cx.run_until_parked();
        frame(cx);
    }
    assert_eq!(
        composer(&shell, &desk, cx),
        (words, files),
        "the same log lies there once"
    );
}

fn note(login: &str, standing: Standing, text: &str, hid_something: bool) -> Note {
    Note {
        author: Author {
            login: login.to_owned(),
            standing,
        },
        text: text.to_owned(),
        hid_something,
        url: None,
        at: time::now(),
    }
}

fn thread(id: &str, is_resolved: bool, note: Note) -> Thread {
    Thread {
        id: id.to_owned(),
        path: Some("lib/split_sheet.dart".to_owned()),
        line: Some(61),
        is_outdated: false,
        is_resolved,
        notes: vec![note],
    }
}

#[gpui_kit::test]
fn comments_name_who_is_outside_and_go_to_the_agent_as_quotes(cx: &mut TestAppContext) {
    let asked: Pr = Pr {
        review: ade_core::forge::Review::ChangesRequested,
        asked_by: vec!["maria".to_owned()],
        open_threads: 2,
        ..pr_42(&[("test", Outcome::Passed)])
    };
    let server = Server::saying(asked);
    *server.threads.lock().unwrap() = vec![
        thread(
            "one",
            false,
            note("maria", Standing::Insider, "Name it Share.", false),
        ),
        thread(
            "two",
            false,
            note("devon", Standing::Outsider, "The field jumps.", true),
        ),
        thread(
            "old",
            true,
            note("maria", Standing::Insider, "Done already.", false),
        ),
    ];
    let bus = EventBus::default();
    let mut replies = bus.subscribe();
    let (desk, shell, cx) = followed_on(cx, &server, &bus);
    let _home = lives_somewhere(&desk, cx);
    wait_for(cx, "Name it Share.");
    let told = sheet(cx);
    for words in [
        "Comments",
        "devon",
        "outside",
        "split_sheet.dart:61",
        "Hidden text was removed",
    ] {
        assert!(told.contains(words), "{words} in {told}");
    }
    assert!(!told.contains("Done already."));
    cx.update(|window, _| {
        let gives = window.find(ids::CHANGES_PR);
        assert_eq!(gives.label(), Some("Ask Claude to fix 2 comments"));
    });
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the comments to lie in the field", |cx| {
        !composer(&shell, &desk, cx).1.is_empty()
    });
    let (words, files) = composer(&shell, &desk, cx);
    assert_eq!(words, "Address the review comments on PR 42");
    let marked = mark_in(&mut replies);
    let mut both = Strangers::person("maria");
    both.meet(&Strangers::person("devon"));
    assert_eq!(
        marked.as_ref(),
        Some(&both),
        "it is watched before it reads"
    );
    assert_eq!(mark_of(&desk, cx), Some(both), "and after a long rest too");
    let given = std::fs::read_to_string(&files[0]).unwrap();
    assert!(given.contains("(review by @devon, outside)\n> The field jumps."));
}

#[gpui_kit::test]
fn over_the_files_the_sheet_opens_by_its_line_and_leads_back(cx: &mut TestAppContext) {
    let server = failing();
    let (desk, _shell, cx) = followed(cx, &server);
    wait_for(cx, "Uneven splits");
    desk.write(cx, FILE, "a fix\n", 1);
    wait_until(cx, "the files to take the place", |cx| sheet(cx).is_empty());
    click(ids::CHANGES_PR_OVER, cx);
    assert!(sheet(cx).contains("Uneven splits"));
    click(ids::PR_BACK, cx);
    assert!(sheet(cx).is_empty());
    cx.update(|window, _| assert!(window.find(ids::changed_file(FILE)).visible()));
}

#[gpui_kit::test]
fn a_failed_check_is_run_again_from_under_its_log(cx: &mut TestAppContext) {
    let server = failing();
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_for(cx, "Some tests failed.");
    click(ids::PR_RUN_AGAIN, cx);
    wait_until(cx, "the job to start", |_| {
        !server.heard("again").is_empty()
    });
    assert_eq!(server.heard("again"), ["again 4"]);
}

#[gpui_kit::test]
fn a_new_comment_is_given_too_and_not_the_file_of_yesterday(cx: &mut TestAppContext) {
    let asked = |count: u32, minute: i64| Pr {
        review: ade_core::forge::Review::ChangesRequested,
        asked_by: vec!["maria".to_owned()],
        open_threads: count,
        changed_at: time::now() + chrono::Duration::minutes(minute),
        ..pr_42(&[("test", Outcome::Passed)])
    };
    let of_maria = |id: &str, text: &str| {
        let said = note("maria", Standing::Insider, text, false);
        thread(id, false, said)
    };
    let server = Server::saying(asked(1, 0));
    *server.threads.lock().unwrap() = vec![of_maria("one", "Name it Share.")];
    let (desk, shell, cx) = followed(cx, &server);
    let _home = lives_somewhere(&desk, cx);
    wait_for(cx, "Name it Share.");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the first file", |cx| {
        composer(&shell, &desk, cx).1.len() == 1
    });

    server
        .threads
        .lock()
        .unwrap()
        .push(of_maria("two", "And round it."));
    server.says(Ok(asked(2, 1)));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_for(cx, "And round it.");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the second file", |cx| {
        composer(&shell, &desk, cx).1.len() == 2
    });
    let files = composer(&shell, &desk, cx).1;
    let second = std::fs::read_to_string(&files[1]).unwrap();
    assert!(second.contains("And round it."), "{second}");
}

#[gpui_kit::test]
fn comments_stay_when_they_could_not_be_read_again(cx: &mut TestAppContext) {
    let asked = |minute: i64| Pr {
        review: ade_core::forge::Review::ChangesRequested,
        asked_by: vec!["maria".to_owned()],
        open_threads: 1,
        changed_at: time::now() + chrono::Duration::minutes(minute),
        ..pr_42(&[("test", Outcome::Passed)])
    };
    let server = Server::saying(asked(0));
    let said = note("maria", Standing::Insider, "Name it Share.", false);
    *server.threads.lock().unwrap() = vec![thread("one", false, said)];
    let (desk, _shell, cx) = followed(cx, &server);
    wait_for(cx, "Name it Share.");
    let before = server.heard("threads").len();
    *server.is_silent.lock().unwrap() = true;
    server.says(Ok(asked(1)));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_until(cx, "the second reading", |_| {
        server.heard("threads").len() > before
    });
    for _ in 0..20 {
        cx.run_until_parked();
        frame(cx);
    }
    assert!(sheet(cx).contains("Name it Share."), "it is still open");
    assert_eq!(
        server.heard("threads").len(),
        before + 1,
        "and not asked in a circle"
    );
}

#[gpui_kit::test]
fn running_checks_stand_as_a_strip_that_folds_when_all_have_passed(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Runs), ("lint", Outcome::Passed)]));
    let (desk, _shell, cx) = followed(cx, &server);
    let strip = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.update(|window, _| {
            let strip = window.try_find(ids::PR_STRIP)?;
            Some((strip.label()?.to_owned(), strip.bounds().size.height))
        })
    };
    wait_until(cx, "the strip", |cx| strip(cx).is_some());
    let (told, whole) = strip(cx).unwrap();
    assert_eq!(told, "PR 42, checks: 1 of 2");

    server.says(Ok(pr_42(&[
        ("test", Outcome::Passed),
        ("lint", Outcome::Passed),
    ])));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_until(cx, "the last check", |cx| {
        strip(cx).is_some_and(|(told, _)| told == "PR 42, checks: 2 of 2")
    });
    let passes = |millis: u64, cx: &mut VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(millis));
        cx.run_until_parked();
        strip(cx).map(|(_, height)| height)
    };
    assert_eq!(passes(450, cx), Some(whole), "it stands for half a second");
    let folding = passes(150, cx).unwrap();
    assert!(folding < whole, "then it folds");
    assert_eq!(passes(400, cx), None);
}

fn marks_by_the_log(from_a_fork: bool, cx: &mut TestAppContext) -> [Option<Strangers>; 2] {
    let server = failing();
    server.says(Ok(Pr {
        from_a_fork,
        ..pr_42(&[("test", Outcome::Failed)])
    }));
    let bus = EventBus::default();
    let mut replies = bus.subscribe();
    let (desk, shell, cx) = followed_on(cx, &server, &bus);
    let _home = lives_somewhere(&desk, cx);
    wait_for(cx, "Some tests failed.");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the log to lie in the field", |cx| {
        !composer(&shell, &desk, cx).1.is_empty()
    });
    [mark_in(&mut replies), mark_of(&desk, cx)]
}

#[gpui_kit::test]
fn the_log_of_a_fork_marks_the_session(cx: &mut TestAppContext) {
    let github = Some(Strangers::place("GitHub"));
    assert_eq!(marks_by_the_log(true, cx), [github.clone(), github]);
}

#[gpui_kit::test]
fn the_log_of_my_own_branch_marks_nothing(cx: &mut TestAppContext) {
    assert_eq!(marks_by_the_log(false, cx), [None, None]);
}
