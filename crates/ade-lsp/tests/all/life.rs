use std::collections::BTreeSet;

use ade_lsp::{Applying, Event, Lead, LspError, Standing};

use crate::support::{Desk, PATIENCE, lives, until};

const TEXT: &str = "fn total() {}\nlet a = \"\u{1f389}\"; total();\n";

fn asks(desk: &Desk, text: &str) -> usize {
    let at = text.rfind("total").unwrap();
    let found = desk.servers.leads(&desk.path, at, Lead::Definition).wait();
    let found = found.unwrap();
    assert_eq!(found[0].path, desk.path);
    found[0].place.start.wide
}

#[test]
fn a_server_is_started_by_the_first_file_and_ends_with_all_its_children() {
    let desk = Desk::new("has-a-child");
    desk.opens(TEXT);
    assert_eq!(asks(&desk, TEXT), 3, "asked before it was ready");
    desk.stands(|it| *it == Standing::Ready);
    let (server, child) = (desk.numbers("began")[0], desk.numbers("child")[0]);
    assert!(lives(server) && lives(child));
    let log = desk.room.path().join("log");
    let room = desk.room;
    desk.servers.ends();
    assert!(!lives(server) && !lives(child), "nobody is left behind");
    let log = std::fs::read_to_string(log).unwrap();
    assert!(log.contains("shutdown") && log.contains("exit"), "{log}");
    drop(room);
}

#[test]
fn a_server_that_fell_comes_back_with_the_text_as_it_is_now() {
    let desk = Desk::new("");
    desk.opens(TEXT);
    desk.stands(|it| *it == Standing::Ready);
    desk.changes("crash");
    let fallen = desk.stands(|it| matches!(it, Standing::Fallen { .. }));
    let Standing::Fallen { starts_again, said } = fallen else {
        panic!("it fell");
    };
    assert!(
        starts_again && said.iter().any(|it| it == "a bug of the server"),
        "{said:?}"
    );
    desk.changes(TEXT);
    desk.stands(|it| *it == Standing::Ready);
    assert_eq!(asks(&desk, TEXT), 3);
    assert_eq!(desk.numbers("began").len(), 2);
    let last = desk
        .log()
        .into_iter()
        .rfind(|line| line.starts_with("text "));
    assert_eq!(last, Some(format!("text {TEXT:?}")));
}

#[test]
fn after_three_falls_it_lies_until_somebody_asks() {
    let desk = Desk::new("refuses");
    desk.opens(TEXT);
    let lies = |it: &Standing| {
        matches!(
            it,
            Standing::Fallen {
                starts_again: false,
                ..
            }
        )
    };
    let Standing::Fallen { said, .. } = desk.stands(lies) else {
        panic!("it lies");
    };
    assert_eq!(said, ["the toolchain is not there"]);
    assert_eq!(desk.numbers("began").len(), 3);
    let refused = desk.servers.leads(&desk.path, 0, Lead::Definition).wait();
    assert_eq!(refused, Err(LspError::Gone));
}

#[test]
fn a_missing_server_names_the_command_that_brings_it() {
    let desk = Desk::new("missing");
    desk.opens(TEXT);
    let standing = desk.stands(|it| matches!(it, Standing::Missing { .. }));
    let wanted = Standing::Missing {
        program: "rust-analyzer",
        install: "rustup component add rust-analyzer",
    };
    assert_eq!(standing, wanted);
}

#[test]
fn a_server_that_is_still_reading_says_so() {
    let desk = Desk::new("reads");
    desk.opens(TEXT);
    desk.stands(|it| *it == Standing::Reading);
    desk.stands(|it| *it == Standing::Ready);
}

#[test]
fn a_question_it_was_not_made_for_is_refused_at_once() {
    let desk = Desk::new("");
    desk.opens(TEXT);
    let refused = desk.servers.leads(&desk.path, 0, Lead::References).wait();
    assert_eq!(refused, Err(LspError::Unable));
    let nobody = desk
        .servers
        .tells_of(&desk.room.path().join("a.md"), 0)
        .wait();
    assert_eq!(nobody, Err(LspError::Nobody));
    until("the log", || (!desk.log().is_empty()).then_some(()));
}

#[test]
fn a_server_hears_of_every_source_that_changes_under_its_root() {
    let desk = Desk::new("");
    desk.opens(TEXT);
    desk.stands(|it| *it == Standing::Ready);
    let root = desk.path.parent().unwrap().to_owned();
    std::fs::write(root.join("notes.txt"), "no source").unwrap();
    std::fs::create_dir(root.join("cart")).unwrap();
    let log = desk.room.path().join("log");
    let mut turn = 0;
    until("the word of the disk", || {
        turn += 1;
        std::fs::write(root.join("cart/one.rs"), format!("// {turn}\n")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(400));
        let log = std::fs::read_to_string(&log).unwrap();
        log.contains("workspace/didChangeWatchedFiles")
            .then_some(())
    });
}

#[test]
fn a_server_that_never_begins_is_taken_for_fallen() {
    let desk = Desk::new("never-begins");
    desk.opens(TEXT);
    desk.stands(|it| matches!(it, Standing::Fallen { .. }));
    let server = desk.numbers("began")[0];
    until("the hung one to be gone", || (!lives(server)).then_some(()));
}

#[test]
fn a_server_that_stops_answering_is_told_of_and_starts_anew_when_asked() {
    let desk = Desk::new("hangs");
    desk.opens(TEXT);
    desk.stands(|it| *it == Standing::Ready);
    let first = desk.numbers("began")[0];
    let asked = desk.servers.tells_of(&desk.path, 3);
    desk.stands(|it| *it == Standing::Silent);
    assert!(lives(first), "nobody ends it unasked");
    desk.servers.asks_again(desk.key());
    assert_eq!(asked.wait(), Err(LspError::Gone));
    desk.stands(|it| *it == Standing::Ready);
    until("the first to be gone", || (!lives(first)).then_some(()));
    assert_eq!(asks(&desk, TEXT), 3, "the new one answers");
}

#[test]
fn a_server_is_gone_before_its_folder_is() {
    let desk = Desk::new("has-a-child");
    desk.opens(TEXT);
    desk.stands(|it| *it == Standing::Ready);
    let (server, child) = (desk.numbers("began")[0], desk.numbers("child")[0]);
    let left = desk.servers.leaves(desk.room.path(), PATIENCE);
    left.blocking_recv().unwrap();
    assert!(!lives(server) && !lives(child));
    let asked = desk.servers.leads(&desk.path, 3, Lead::Definition).wait();
    assert_eq!(asked, Err(LspError::Nobody));
}

#[test]
fn a_rename_that_moves_files_is_refused_whole() {
    let desk = Desk::new("knows-all,moves-files");
    desk.opens(TEXT);
    let renamed = desk.servers.renames(&desk.path, 3, "sum").wait();
    assert_eq!(renamed.unwrap_err(), LspError::MovesFiles);
}

#[test]
fn a_change_of_another_file_is_a_reason_to_ask_for_mistakes_anew() {
    let desk = Desk::new("pulls");
    desk.opens(TEXT);
    desk.stands(|it| *it == Standing::Ready);
    let asked = || {
        let log = desk.log();
        let asked = log.iter().filter(|line| *line == "textDocument/diagnostic");
        asked.count()
    };
    until("the first question", || (asked() > 0).then_some(()));
    let before = asked();
    let other = desk.path.with_file_name("other.rs");
    desk.servers.changed_on_the_disk(vec![other]);
    until("another question", || (asked() > before).then_some(()));
}

fn is_asked_to_change_files(desk: &Desk) -> Applying {
    let remedies = desk.servers.remedies(&desk.path, 3..3, Vec::new()).wait();
    let remedies = remedies.unwrap();
    let shout = remedies.iter().find(|it| it.has_a_command()).unwrap();
    let ran = desk.servers.runs(&desk.path, shout).unwrap();
    ran.wait().unwrap();
    until("the edits", || match desk.told.recv().unwrap() {
        Event::Rewrites(edits, applying) => {
            assert_eq!(edits.unwrap().len(), 1);
            Some(applying)
        }
        _ => None,
    })
}

#[test]
fn a_server_hears_that_its_edits_landed_only_when_they_did() {
    let desk = Desk::new("knows-all");
    desk.opens(TEXT);
    let heard = |words: &str| {
        let log = desk.log();
        log.iter().filter(|line| *line == words).count()
    };
    let (landed, refused) = ("heard {\"applied\":true}", "heard {\"applied\":false}");
    let applying = is_asked_to_change_files(&desk);
    asks(&desk, TEXT);
    assert_eq!((heard(landed), heard(refused)), (0, 0), "nobody decided");
    applying.is_done(true);
    until("the first word", || (heard(landed) == 1).then_some(()));
    drop(is_asked_to_change_files(&desk));
    until("the second word", || (heard(refused) == 1).then_some(()));
    assert_eq!(heard(landed), 1);
}

#[test]
fn a_project_is_checked_only_when_no_agent_works_in_it() {
    let desk = Desk::new("reads");
    let checks = || {
        let log = desk.log();
        let checks = log.iter().filter(|it| *it == "rust-analyzer/runFlycheck");
        checks.count()
    };
    let checked = |times: usize| {
        until("a check", || (checks() == times).then_some(()));
    };
    desk.opens(TEXT);
    checked(1);
    desk.servers.is_saved(&desk.path);
    checked(2);
    let folder = desk.path.parent().unwrap().to_owned();
    desk.servers.agents_work_in(BTreeSet::from([folder]));
    desk.servers.is_saved(&desk.path);
    asks(&desk, TEXT);
    assert_eq!(checks(), 2, "an agent works");
    desk.servers.agents_work_in(BTreeSet::new());
    checked(3);
}
