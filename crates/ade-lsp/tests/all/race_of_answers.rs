use std::time::Duration;

use ade_lsp::{Lead, Standing};

use crate::support::{Desk, until};

const TEXT: &str = "fn one() {}\nfn two() {}\none(); two();\n";

#[test]
fn a_late_answer_belongs_to_its_own_question() {
    let desk = Desk::new("first-is-late");
    desk.opens(TEXT);
    let place = |word: &str| TEXT.rfind(word).unwrap();
    let first = desk
        .servers
        .leads(&desk.path, place("one"), Lead::Definition);
    let second = desk
        .servers
        .leads(&desk.path, place("two"), Lead::Definition);
    let line = |found: Vec<ade_lsp::Target>| found[0].place.start.line;
    assert_eq!(line(second.wait().unwrap()), 1, "it came first");
    assert_eq!(line(first.wait().unwrap()), 0);
}

#[test]
fn a_question_nobody_waits_for_is_taken_back() {
    let desk = Desk::new("first-is-late");
    desk.opens(TEXT);
    desk.stands(|it| *it == Standing::Ready);
    let mut asked = Box::pin(desk.servers.leads(&desk.path, 0, Lead::Definition));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    runtime.block_on(async {
        let soon = tokio::time::timeout(Duration::from_millis(200), &mut asked).await;
        assert!(soon.is_err(), "the answer is late");
    });
    drop(asked);
    until("the server to hear of it", || {
        let log = desk.log();
        log.iter()
            .any(|line| line.starts_with("cancelled"))
            .then_some(())
    });
    let hover = desk.servers.tells_of(&desk.path, 4).wait().unwrap();
    assert_eq!(hover.unwrap().words, "one", "the next question is answered");
}

#[test]
fn a_question_is_answered_for_the_text_that_was_typed_before_it() {
    let desk = Desk::new("");
    desk.opens(TEXT);
    for at in 0..50 {
        let text = format!("{}fn sum{at}() {{}}\n\u{1f389} sum{at}", "\n".repeat(at));
        desk.changes(&text);
        let place = text.rfind("sum").unwrap();
        let found = desk.servers.leads(&desk.path, place, Lead::Definition);
        assert_eq!(found.wait().unwrap()[0].place.start.line, at);
        let told = desk.servers.tells_of(&desk.path, place).wait().unwrap();
        assert_eq!(told.unwrap().words, format!("sum{at}"));
    }
}

#[test]
fn mistakes_are_told_by_the_server_and_asked_for() {
    let desk = Desk::new("pulls");
    desk.opens("bad\nwrong\n");
    assert_eq!(desk.mistakes(2), ["bad", "wrong"]);
    desk.changes("\u{1f389} bad\nwrong wrong\n");
    assert_eq!(desk.mistakes(3), ["bad", "wrong", "wrong"]);
    desk.changes("fine\n");
    assert!(desk.mistakes(0).is_empty());
}

#[test]
fn mistakes_that_come_late_are_told_with_the_text_they_were_counted_on() {
    let desk = Desk::new("lags");
    desk.opens("fine\n");
    assert!(desk.mistakes(0).is_empty());
    desk.changes("fine\n\u{1f389} bad bad\n");
    assert!(desk.mistakes(0).is_empty(), "counted before the change");
    desk.changes("bad\n");
    assert_eq!(desk.mistakes(2), ["bad", "bad"], "the text is another now");
}

#[test]
fn what_was_asked_for_keeps_its_words_when_the_server_tells_of_a_newer_text() {
    let desk = Desk::new("pulls");
    desk.opens("bad\nwrong\n");
    assert_eq!(desk.mistakes(2), ["bad", "wrong"]);
    desk.changes("fine\nfine\nbad\nwrong\n");
    assert_eq!(
        desk.next_mistakes(),
        ["bad", "wrong"],
        "not asked again yet"
    );
    assert_eq!(desk.next_mistakes(), ["bad", "wrong"], "asked again");
}

#[test]
fn a_mistake_said_once_about_a_text_that_is_forgotten_is_told() {
    let desk = Desk::new("lags,once");
    desk.opens("fine\n");
    assert!(desk.mistakes(0).is_empty());
    let mut text = "fine\nbad\n".to_owned();
    desk.changes(&text);
    for turn in 0..12 {
        text.push_str(&format!("{turn}\n"));
        desk.changes(&text);
    }
    desk.has_heard_all_the_server_said();
    let log = desk.log();
    let said: Vec<&String> = log.iter().filter(|it| it.starts_with("said")).collect();
    assert_eq!(said, ["said 0 of version 1", "said 1 of version 2"]);
    assert_eq!(
        desk.mistakes_told_by_now(),
        [["bad"]],
        "it is not said again"
    );
}

#[test]
fn offers_renames_and_a_form_are_told_in_the_places_of_the_text() {
    let desk = Desk::new("knows-all");
    let text = "\u{1f389}  total  total Has";
    desk.opens(text);
    let offers = desk.servers.offers(&desk.path, text.len()).wait().unwrap();
    let labels: Vec<&str> = offers.all.iter().map(|it| it.label.as_str()).collect();
    assert_eq!(labels, ["HashSet", "HashMap", "has_all"]);
    let import = desk.servers.brings_along(&desk.path, &offers.all[1]).wait();
    assert_eq!(import.unwrap()[0].new, "use map;\n");
    let formed = desk.servers.forms(&desk.path, 4, true).wait().unwrap();
    assert_eq!(formed.apply(text).unwrap(), "\u{1f389} total total Has");
    let at = text.find("total").unwrap();
    let renamed = desk.servers.renames(&desk.path, at, "sum").wait().unwrap();
    let spans = renamed[0].spans(text).unwrap();
    assert_eq!(spans.apply(text).unwrap(), "\u{1f389}  sum  sum Has");
}
