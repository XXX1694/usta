use std::path::Path;
use std::sync::Arc;

use ade_core::{SessionId, Stage, Timeline, TraceEvent, TraceKind, TracePayload};
use chrono::DateTime;

use super::super::described::described;
use super::super::{Work, to_commit, turns_since};

mod refused;

const CART: [&str; 2] = ["cart.js", "tax.js"];
const NOTES: [&str; 1] = ["src/notes.txt"];
const HARBOR: &str = "/work/harbor";

fn work<'a>(root: &'a str, opened: &'a str) -> Work<'a> {
    Work {
        root: Path::new(root),
        opened: Path::new(opened),
    }
}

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

fn talk(steps: &[(TraceKind, &str)]) -> Timeline {
    let steps = steps.iter().zip(10..);
    Timeline::from_events(steps.map(|((kind, said), at)| told(*kind, said, at)))
}

fn commit_of(talk: &Timeline, changed: &[&str]) -> Option<(Option<String>, Option<String>)> {
    let harbor = work(HARBOR, HARBOR);
    let turn = to_commit(turns_since(talk.items(), None), changed, &harbor)?;
    let told = turn.answered.and_then(|answer| described(answer, changed));
    Some((told, turn.task))
}

fn names_it(work: &Work<'_>, edited: &str, changed: &[&str]) -> bool {
    let talk = talk(&[
        (TraceKind::Prompt, "Reword the notes"),
        (TraceKind::FileEdit, edited),
        (TraceKind::Message, "The notes greet a guest at night."),
    ]);
    let turn = to_commit(turns_since(talk.items(), None), changed, work);
    turn.is_some_and(|turn| turn.answered.is_some())
}

fn named(steps: &[(TraceKind, &str)], changed: &[&str]) -> (Option<String>, Option<String>) {
    commit_of(&talk(steps), changed).unwrap()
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
        let harbor = work(HARBOR, HARBOR);
        let turn = to_commit(turns_since(timeline.items(), committed), &CART, &harbor);
        turn.and_then(|turn| turn.task)
    };
    assert_eq!(named(None).as_deref(), Some("Count the items"));
    assert_eq!(named(Some(15)).as_deref(), Some("Add the tax"));
    assert_eq!(named(Some(35)), None);
}

#[test]
fn what_the_agent_said_after_its_edits_describes_the_commit() {
    let (described, task) = named(
        &[
            (TraceKind::Prompt, "Count the items"),
            (TraceKind::Message, "I will look at the cart first."),
            (TraceKind::FileEdit, "cart.js"),
            (TraceKind::Message, "The cart counts each item once."),
        ],
        &CART,
    );
    assert_eq!(described.as_deref(), Some("The cart counts each item once"));
    assert_eq!(task.as_deref(), Some("Count the items"));
}

#[test]
fn the_last_words_after_the_last_edit_are_the_answer() {
    let (described, _) = named(
        &[
            (TraceKind::Prompt, "Count the items"),
            (TraceKind::FileEdit, "cart.js"),
            (TraceKind::Message, "The cart has one helper for its total."),
            (TraceKind::FileEdit, "tax.js"),
            (TraceKind::Message, "The tests of the cart run once more."),
            (TraceKind::Message, "The cart counts each item once."),
        ],
        &CART,
    );
    assert_eq!(described.as_deref(), Some("The cart counts each item once"));
}

#[test]
fn without_a_word_after_the_edits_the_request_names_the_commit() {
    let said_before: [(TraceKind, &str); 3] = [
        (TraceKind::Prompt, "Count the items"),
        (TraceKind::Message, "I will count every item once."),
        (TraceKind::FileEdit, "cart.js"),
    ];
    let between: [(TraceKind, &str); 4] = [
        (TraceKind::Prompt, "Count the items"),
        (TraceKind::FileEdit, "cart.js"),
        (TraceKind::Message, "The cart has one helper for its total."),
        (TraceKind::FileEdit, "tax.js"),
    ];
    let asks: [(TraceKind, &str); 3] = [
        (TraceKind::Prompt, "Count the items"),
        (TraceKind::FileEdit, "cart.js"),
        (TraceKind::Message, "Should the gifts count too?"),
    ];
    let by_hand: [(TraceKind, &str); 2] = [
        (TraceKind::Prompt, "Count the items"),
        (TraceKind::Message, "The cart counts each item once."),
    ];
    for (name, steps) in [
        ("what it would do and nothing after", &said_before[..]),
        ("a word between two edits and none after the last", &between),
        ("the agent ended with a question", &asks),
        ("the edits were made by hand", &by_hand),
    ] {
        let (described, task) = named(steps, &CART);
        assert_eq!(described, None, "{name}");
        assert_eq!(task.as_deref(), Some("Count the items"), "{name}");
    }
}

#[test]
fn of_several_turns_whose_edits_are_in_the_commit_the_first_describes_it() {
    let (described, task) = named(
        &[
            (TraceKind::Prompt, "Count the items"),
            (TraceKind::FileEdit, "cart.js"),
            (TraceKind::Message, "The cart counts each item once."),
            (TraceKind::Prompt, "Add the tax"),
            (TraceKind::FileEdit, "tax.js"),
            (TraceKind::Message, "Added the tax to the total."),
        ],
        &CART,
    );
    assert_eq!(described.as_deref(), Some("The cart counts each item once"));
    assert_eq!(task.as_deref(), Some("Count the items"));
}

#[test]
fn a_turn_whose_edits_are_not_in_the_commit_does_not_name_it() {
    let steps = [
        (TraceKind::Prompt, "Count the bells"),
        (TraceKind::FileEdit, "/work/harbor/bells.txt"),
        (TraceKind::Message, "The bells are counted once."),
        (TraceKind::Prompt, "Reword the notes"),
        (TraceKind::FileEdit, "/work/harbor/bells.txt"),
        (TraceKind::FileEdit, "/work/harbor/src/notes.txt"),
        (TraceKind::Message, "The notes greet a guest at night."),
        (TraceKind::Prompt, "Name the bell too"),
        (TraceKind::FileEdit, "/work/harbor/src/notes.txt"),
        (TraceKind::Message, "The notes name the bell too."),
    ];
    let (described, task) = named(&steps, &NOTES);
    assert_eq!(
        described.as_deref(),
        Some("The notes greet a guest at night")
    );
    assert_eq!(task.as_deref(), Some("Reword the notes"));
    let (described, task) = named(&steps, &["bells.txt", "src/notes.txt"]);
    assert_eq!(described.as_deref(), Some("The bells are counted once"));
    assert_eq!(task.as_deref(), Some("Count the bells"));
}

#[test]
fn a_file_is_known_by_its_whole_path_from_the_folder_of_the_work() {
    let harbor = work(HARBOR, HARBOR);
    for (edited, is_in_the_commit) in [
        ("src/notes.txt", true),
        ("./src/notes.txt", true),
        ("src/./notes.txt", true),
        ("docs/../src/notes.txt", true),
        ("/work/harbor/src/notes.txt", true),
        ("/work/harbor/./src/notes.txt", true),
        ("notes.txt", false),
        ("docs/src/notes.txt", false),
        ("/work/harbor/other/src/notes.txt", false),
        ("/work/harbor/mysrc/notes.txt", false),
        ("/work/harbor/docs/notes.txt", false),
        ("/work/harbor/src/old-notes.txt", false),
        ("/work/harbor-old/src/notes.txt", false),
        ("/elsewhere/src/notes.txt", false),
        ("../harbor-old/src/notes.txt", false),
        ("/src/notes.txt", false),
        ("", false),
    ] {
        let named = names_it(&harbor, edited, &NOTES);
        assert_eq!(named, is_in_the_commit, "{edited}");
    }
    let at_the_top = ["Cargo.toml", "README.md"];
    for (edited, is_in_the_commit) in [
        ("Cargo.toml", true),
        ("/work/harbor/README.md", true),
        ("/work/harbor/crates/cart/Cargo.toml", false),
        ("/work/harbor/docs/README.md", false),
        ("crates/cart/Cargo.toml", false),
    ] {
        let named = names_it(&harbor, edited, &at_the_top);
        assert_eq!(named, is_in_the_commit, "{edited}");
    }
}

#[test]
fn the_folder_of_the_work_may_be_spelled_in_two_ways() {
    let linked = work("/private/work/harbor", HARBOR);
    for (edited, is_in_the_commit) in [
        ("src/notes.txt", true),
        ("/work/harbor/src/notes.txt", true),
        ("/private/work/harbor/src/notes.txt", true),
        ("/work/harbor/other/src/notes.txt", false),
        ("/private/work/harbor/other/src/notes.txt", false),
        ("/work/src/notes.txt", false),
        ("/private/work/harbor-old/src/notes.txt", false),
    ] {
        let named = names_it(&linked, edited, &NOTES);
        assert_eq!(named, is_in_the_commit, "{edited}");
    }
}

#[test]
fn a_project_deeper_in_the_repository_is_counted_from_the_top_of_it() {
    let deeper = work(HARBOR, "/work/harbor/app");
    let of_the_app = ["app/src/notes.txt"];
    for (edited, changed, is_in_the_commit) in [
        ("src/notes.txt", &of_the_app[..], true),
        ("/work/harbor/app/src/notes.txt", &of_the_app, true),
        ("src/notes.txt", &NOTES, false),
        ("/work/harbor/app/src/notes.txt", &NOTES, false),
        ("../src/notes.txt", &NOTES, true),
        ("/work/harbor/src/notes.txt", &NOTES, true),
    ] {
        let named = names_it(&deeper, edited, changed);
        assert_eq!(named, is_in_the_commit, "{edited} in {changed:?}");
    }
    let deeper_and_linked = work("/private/work/harbor", "/work/harbor/app");
    for (edited, changed, is_in_the_commit) in [
        ("src/notes.txt", &NOTES[..], false),
        ("/work/harbor/app/src/notes.txt", &NOTES, false),
        ("src/notes.txt", &of_the_app, false),
        ("/private/work/harbor/app/src/notes.txt", &of_the_app, true),
        ("/private/work/harbor/src/notes.txt", &NOTES, true),
    ] {
        let named = names_it(&deeper_and_linked, edited, changed);
        assert_eq!(named, is_in_the_commit, "{edited} in {changed:?}");
    }
}

#[test]
fn when_no_edit_is_in_the_commit_the_first_request_names_it_and_no_sentence() {
    let (described, task) = named(
        &[
            (TraceKind::Prompt, "Count the bells"),
            (TraceKind::FileEdit, "bells.txt"),
            (TraceKind::Message, "The bells are counted once."),
            (TraceKind::Prompt, "Ring the bells at noon"),
            (TraceKind::FileEdit, "bells.txt"),
            (TraceKind::Message, "The bells ring at noon."),
        ],
        &NOTES,
    );
    assert_eq!(described, None);
    assert_eq!(task.as_deref(), Some("Count the bells"));
}

#[test]
fn a_yes_in_between_belongs_to_the_turn_and_thanks_after_it_do_not_describe() {
    let (described, task) = named(
        &[
            (TraceKind::Prompt, "Add the tax"),
            (TraceKind::Message, "Should it be rounded to cents?"),
            (TraceKind::Prompt, "yes"),
            (TraceKind::FileEdit, "tax.js"),
            (TraceKind::Message, "Added the tax, rounded to cents."),
            (TraceKind::Prompt, "thanks"),
            (TraceKind::Message, "You are welcome, ask me anything else."),
        ],
        &CART,
    );
    assert_eq!(
        described.as_deref(),
        Some("Added the tax, rounded to cents")
    );
    assert_eq!(task.as_deref(), Some("Add the tax"));
}

#[test]
fn what_a_helper_edited_counts_for_the_turn_that_sent_it() {
    let launch = told(TraceKind::Subagent, "Reword the notes", 11);
    let mut edit = TraceEvent::clone(&told(TraceKind::FileEdit, "src/notes.txt", 12));
    edit.parent_id = Some(launch.id);
    let talk = Timeline::from_events([
        told(TraceKind::Prompt, "Reword the notes", 10),
        launch,
        Arc::new(edit),
        told(TraceKind::Message, "The notes greet a guest at night.", 13),
    ]);
    let is_of_a_helper = |item: &ade_core::TimelineItem| item.is_subagent();
    assert!(talk.items().iter().any(is_of_a_helper), "a helper worked");
    let (described, _) = commit_of(&talk, &NOTES).unwrap();
    assert_eq!(
        described.as_deref(),
        Some("The notes greet a guest at night")
    );
}
