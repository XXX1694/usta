use std::sync::Arc;

use ade_core::forge::Repo;
use ade_core::{SessionId, Stage, Timeline, TraceKind};
use ade_words::{Tongue, said_in};
use chrono::DateTime;

use super::*;
use crate::forge::to_fix_the_check;

fn told(kind: TraceKind, said: &str, at: i64) -> Arc<TraceEvent> {
    let payload = match kind {
        TraceKind::FileEdit => TracePayload::FileEdit {
            path: said.to_owned(),
            added: 1,
            removed: 0,
            diff: String::new(),
        },
        _ => TracePayload::Text {
            text: said.to_owned(),
        },
    };
    let mut event = TraceEvent::new(SessionId::new(), Stage::Implementer, "claude", kind, said)
        .with_payload(payload);
    event.started_at = DateTime::from_timestamp(at, 0).unwrap();
    Arc::new(event)
}

fn subject(asked: &str) -> Option<String> {
    match named(asked) {
        Named::Task(task) => Some(task),
        Named::Withheld | Named::Nothing => None,
    }
}

#[test]
fn a_commit_is_named_after_what_was_asked_since_the_last_one() {
    let timeline = Timeline::from_events([
        told(TraceKind::Prompt, "Count the items", 10),
        told(TraceKind::FileEdit, "cart.js", 11),
        told(TraceKind::Prompt, "What is left to do", 20),
        told(TraceKind::Prompt, "Add the tax", 30),
        told(TraceKind::FileEdit, "tax.js", 31),
    ]);
    let named = |committed: Option<i64>| {
        let turns = turns_since(timeline.items(), committed);
        let edited = turns.into_iter().find(|turn| turn.edits);
        edited.and_then(|turn| turn.task)
    };
    assert_eq!(named(None).as_deref(), Some("Count the items"));
    assert_eq!(named(Some(15)).as_deref(), Some("Add the tax"));
    assert_eq!(named(Some(35)), None);
}

fn commit_of(events: Vec<Arc<TraceEvent>>) -> Option<(Option<String>, Option<String>)> {
    let timeline = Timeline::from_events(events);
    let turns = turns_since(timeline.items(), None);
    let edited = turns.iter().position(|turn| turn.edits);
    let turn = turns.get(edited.or(turns.len().checked_sub(1))?)?;
    let told = turn.answered.and_then(|answer| described(answer, &[]));
    Some((told, turn.task.clone()))
}

#[test]
fn what_the_agent_said_after_its_edits_describes_the_commit() {
    let named = commit_of(vec![
        told(TraceKind::Prompt, "Count the items", 10),
        told(TraceKind::Message, "I will look at the cart first.", 11),
        told(TraceKind::FileEdit, "cart.js", 12),
        told(TraceKind::Message, "The cart counts each item once.", 13),
    ]);
    let (described, task) = named.unwrap();
    assert_eq!(described.as_deref(), Some("The cart counts each item once"));
    assert_eq!(task.as_deref(), Some("Count the items"));
}

#[test]
fn without_a_word_after_the_edits_the_request_names_the_commit() {
    for (name, events) in [
        (
            "the agent said what it would do and nothing after",
            vec![
                told(TraceKind::Prompt, "Count the items", 10),
                told(TraceKind::Message, "I will count every item once.", 11),
                told(TraceKind::FileEdit, "cart.js", 12),
            ],
        ),
        (
            "the agent ended with a question",
            vec![
                told(TraceKind::Prompt, "Count the items", 10),
                told(TraceKind::FileEdit, "cart.js", 11),
                told(TraceKind::Message, "Should the gifts count too?", 12),
            ],
        ),
        (
            "the edits were made by hand",
            vec![
                told(TraceKind::Prompt, "Count the items", 10),
                told(TraceKind::Message, "The cart counts each item once.", 11),
            ],
        ),
    ] {
        let (described, task) = commit_of(events).unwrap();
        assert_eq!(described, None, "{name}");
        assert_eq!(task.as_deref(), Some("Count the items"), "{name}");
    }
}

#[test]
fn of_several_turns_with_edits_the_first_describes_the_commit() {
    let (described, task) = commit_of(vec![
        told(TraceKind::Prompt, "Count the items", 10),
        told(TraceKind::FileEdit, "cart.js", 11),
        told(TraceKind::Message, "The cart counts each item once.", 12),
        told(TraceKind::Prompt, "Add the tax", 20),
        told(TraceKind::FileEdit, "tax.js", 21),
        told(TraceKind::Message, "Added the tax to the total.", 22),
    ])
    .unwrap();
    assert_eq!(described.as_deref(), Some("The cart counts each item once"));
    assert_eq!(task.as_deref(), Some("Count the items"));
}

#[test]
fn a_yes_in_between_belongs_to_the_turn_and_thanks_after_it_do_not_describe() {
    let (described, task) = commit_of(vec![
        told(TraceKind::Prompt, "Add the tax", 10),
        told(TraceKind::Message, "Should it be rounded to cents?", 11),
        told(TraceKind::Prompt, "yes", 12),
        told(TraceKind::FileEdit, "tax.js", 13),
        told(TraceKind::Message, "Added the tax, rounded to cents.", 14),
        told(TraceKind::Prompt, "thanks", 15),
        told(
            TraceKind::Message,
            "You are welcome, ask me anything else.",
            16,
        ),
    ])
    .unwrap();
    assert_eq!(
        described.as_deref(),
        Some("Added the tax, rounded to cents")
    );
    assert_eq!(task.as_deref(), Some("Add the tax"));
}

#[test]
fn the_request_goes_whole_under_what_was_done() {
    let words = CommitWords {
        subject: "The cart counts each item once".to_owned(),
        request: under_what_was_done("Fix the cart."),
    };
    assert_eq!(
        words.with_the_request(None).as_deref(),
        Some("The cart counts each item once\n\nFix the cart.")
    );
    let there = words.with_the_request(None);
    assert_eq!(words.with_the_request(there.as_deref()), None);
    let echoed = CommitWords {
        subject: "Fix the cart".to_owned(),
        request: under_what_was_done("Fix the cart."),
    };
    assert_eq!(echoed.with_the_request(None), None, "it is the line itself");
    assert_eq!(under_what_was_done("ok, do it"), None);
    assert_eq!(
        under_what_was_done("Fix the sign-in form\nthe password is hunter2"),
        None
    );
    assert_eq!(
        under_what_was_done("Use sk-ant-api03-AbCdEf1234567890 as the key of the shop"),
        None
    );
}

#[test]
fn a_task_becomes_one_short_line() {
    for (asked, named) in [
        ("Fix the cart.", Some("Fix the cart")),
        (
            "\n  Make the page dark!\nand the menu",
            Some("Make the page dark"),
        ),
        ("@cart.js:3 rename this", Some("rename this")),
        (
            "Посчитай товары в корзине",
            Some("Посчитай товары в корзине"),
        ),
        (
            "Find every place where the total of the cart is counted twice and repair it",
            Some("Find every place where the total of the cart is counted twice and repair"),
        ),
        (
            "Посчитай сумму всех товаров в корзине и покажи её на странице page",
            Some("Посчитай сумму всех товаров в корзине и покажи её на странице page"),
        ),
        ("yes", None),
        ("/compact now", None),
        ("<task-notification> done", None),
        ("", None),
    ] {
        assert_eq!(subject(asked).as_deref(), named, "{asked}");
    }
}

#[test]
fn a_request_longer_than_a_line_can_be_added_whole() {
    let discount = "исправь: в корзине должна быть скидка 10 процентов от пяти товаров";
    assert_eq!(subject(discount).as_deref(), Some(discount), "it fits");
    assert_eq!(whole(discount), None);
    assert_eq!(whole("Fix the cart."), None);
    let long = "Give ten percent off when there are five things in the cart \
                and say so under the total";
    assert_eq!(
        subject(long).as_deref(),
        Some("Give ten percent off when there are five things in the cart")
    );
    assert_eq!(whole(long).as_deref(), Some(long));
    let two = "Fix the cart\n\n@cart.js the total is wrong";
    assert_eq!(
        whole(two).as_deref(),
        Some("Fix the cart\n\nthe total is wrong")
    );
    let endless = "count the cart ".repeat(200);
    assert_eq!(whole(&endless).as_deref(), Some(endless.trim()));
}

#[test]
fn a_request_goes_under_the_line_of_the_commit_and_only_once() {
    let words = |asked: &str| CommitWords {
        subject: subject(asked).unwrap(),
        request: whole(asked),
    };
    let two = words("Fix the cart.\n\n@cart.js the total is wrong");
    assert_eq!(
        two.with_the_request(None).as_deref(),
        Some("Fix the cart\n\nthe total is wrong")
    );
    assert_eq!(
        two.with_the_request(Some("Mine")).as_deref(),
        Some("Mine\n\nFix the cart.\n\nthe total is wrong")
    );
    let there = two.with_the_request(None);
    assert_eq!(two.with_the_request(there.as_deref()), None, "it is there");
    let long = "Give ten percent off when there are five things in the cart \
                and say so under the total";
    let line = "Give ten percent off when there are five things in the cart";
    assert_eq!(
        words(long).with_the_request(None),
        Some(format!("{line}\n\n{long}"))
    );
    assert_eq!(words("Fix the cart.").with_the_request(None), None);
}

#[test]
fn a_request_keeps_on_this_mac_what_a_subject_keeps() {
    for asked in [
        "Fix the parser of the log\nit is in /Users/anna/Secret/app.log",
        "Fix the sign-in form\nthe password is hunter2",
        "Fix the page of the shop\nit is at http://localhost:5173",
        "Fix the page of the shop\nlogin admin / Zima!Leto",
        "Почини вход на странице магазина\nлогин admin, qwe12345",
        "Fix the login page of the shop\nand the menu beside it",
    ] {
        assert!(subject(asked).is_some(), "{asked}");
        assert_eq!(whole(asked), None, "{asked}");
    }
    assert_eq!(whole("ok, do it\nand the menu too"), None);
}

#[test]
fn what_should_stay_on_this_mac_names_no_commit() {
    for asked in [
        "Use sk-ant-api03-AbCdEf1234567890 as the key of the shop",
        "Log in as anna@example.com with password hunter2 and fix it",
        "Log in with the password hunter2 and fix it",
        "Войди с паролем hunter2 и почини вход",
        "Put the token AbCd1234EfGh into the config",
        "Fix /Users/anna/Secret/app.log and the parser",
        "Fix the parser of ~/Secret and the log",
        "Compare it with ../other-shop and repair it",
        "Open file:///Users/anna/notes and repair it",
        "Read C:\\Users\\anna\\notes and repair it",
        "Make it look like https://claude.ai please",
        "Make it look like client-acme.com please",
        "Open http://localhost:5173 and repair the menu",
        "Send the logs to 10.0.12.7 every hour",
        "Send the logs to db-prod.acme.cloud every hour",
        "Run it with DB_PASS=qwertyuiop and repair it",
        "Use qwertyuiopasdfghjklzxcvbnm for the shop",
        "Call the shop at +7 701 123 45 67 when it breaks",
        "Make the page \u{202e}dark for everyone",
        "Make the page \u{7}dark for everyone",
    ] {
        assert_eq!(subject(asked), None, "{asked}");
    }
}

#[test]
fn what_names_no_task_names_no_commit() {
    for asked in [
        "ok, do it",
        "да, давай",
        "Да, так и сделай пожалуйста",
        "yes please go on",
        "do it",
        "error[E0308]: mismatched types",
        "TypeError: total is not a function",
        "[Image #1]",
        "@/Users/anna/Client\\ Acme notes.md fix the typos",
    ] {
        assert_eq!(subject(asked), None, "{asked}");
    }
}

#[test]
fn what_was_put_beside_the_words_is_left_out() {
    for (asked, named) in [
        (
            "\"/Users/anna/Client Acme/release notes.md\" fix the typos here",
            "fix the typos here",
        ),
        (
            "@\"/Users/anna/Client Acme notes.md\" fix the typos here",
            "fix the typos here",
        ),
        (
            "[Image #1] [Image #2] Make the header like this",
            "Make the header like this",
        ),
        (
            "@cart.js \"/Users/anna/Client Acme/a b.md\" count the tax",
            "count the tax",
        ),
    ] {
        assert_eq!(subject(asked).as_deref(), Some(named), "{asked}");
    }
}

#[test]
fn a_repair_of_a_check_is_named_in_the_tongue_of_the_window() {
    let pr = Repo::at("git@github.com:harbor/app.git").unwrap().pr(1);
    let asks = || to_fix_the_check(&pr, "90b36ca11d", "test");
    for (tongue, named) in [
        (Tongue::Russian, "Починить проверку test"),
        (Tongue::English, "Fix the test check"),
    ] {
        let asked = said_in(tongue, asks);
        let asked = enclosed::enclose(&asked, ["/data/given/01/check-test-1a2b.txt"]);
        assert_eq!(subject(&asked).as_deref(), Some(named));
        assert!(asked.contains("PR 1") && asked.contains("90b36ca"));
    }
}
