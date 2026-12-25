use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    BusEvent, Cause, Limit, QueueAsk, QueueDo, QueueDraft, QueueReason, QueueStep, RoutineDo,
    SendState, Store, TaskCheck, Trouble, Unsent, time,
};
use ade_host::wire::ToHost;
use chrono::TimeDelta;

use crate::own_process::ran_in_its_own_process;
use crate::window::PATIENCE;
use crate::yard::Yard;

fn sources_in(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources_in(&path, found);
        } else if path.extension().is_some_and(|end| end == "rs") && !path.ends_with("tests.rs") {
            found.push(path);
        }
    }
}

fn reasons_in(line: &str) -> Vec<String> {
    let begins = line.match_indices("Why::");
    let own = begins.filter(|(at, _)| {
        let before = line[..*at].chars().next_back();
        !before.is_some_and(|sign| sign.is_ascii_alphanumeric())
    });
    own.map(|(at, _)| {
        let name = &line[at + "Why::".len()..];
        name.chars().take_while(char::is_ascii_alphabetic).collect()
    })
    .collect()
}

#[test]
fn every_way_to_an_agent_is_named() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources_in(&own, &mut files);
    let mut ways: BTreeMap<(String, String), usize> = BTreeMap::new();
    let (mut presses, mut makes) = (Vec::new(), Vec::new());
    let mut persons = BTreeSet::new();
    for file in files {
        let name = file.strip_prefix(&own).unwrap().display().to_string();
        let text = fs::read_to_string(&file).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap_or_default();
        for line in code.lines() {
            for why in reasons_in(line) {
                *ways.entry((name.clone(), why)).or_default() += 1;
            }
            if line.contains("line.write(") {
                presses.push(name.clone());
            }
            if line.contains(".types_for_the_person(") {
                persons.insert(name.clone());
            }
            if line.contains("OwnWords {") && !line.contains("impl") {
                makes.push(format!("{name}: {}", line.trim()));
            }
        }
    }
    let ways: Vec<(&str, &str, usize)> = ways
        .iter()
        .map(|((file, why), count)| (file.as_str(), why.as_str(), *count))
        .collect();
    assert_eq!(
        ways,
        [
            ("own_words.rs", "Mend", 1),
            ("own_words.rs", "Repair", 1),
            ("own_words.rs", "Reset", 1),
            ("own_words.rs", "Said", 1),
            ("own_words.rs", "Task", 1),
            ("seats.rs", "Answer", 1),
            ("seats.rs", "Person", 1),
            ("seats.rs", "Reset", 1),
        ],
        "a new way to type into an agent is a decision, not a detail"
    );
    assert_eq!(presses, ["seats.rs"; 5], "nobody goes past a seat");
    assert_eq!(makes, ["own_words.rs: pub(crate) struct OwnWords {"]);
    let persons: Vec<&str> = persons.iter().map(String::as_str).collect();
    assert_eq!(
        persons,
        ["phone/known.rs", "seats/phone.rs", "serve.rs"],
        "what a person typed, and /remote-control after a press on Send to phone"
    );
}

#[test]
fn words_of_usta_are_made_in_four_ways_only() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/own_words.rs");
    let text = fs::read_to_string(file).unwrap();
    let made = text.lines().filter(|line| line.contains("-> Self {"));
    let named = made.map(|line| line.split(['(', ')']).nth(2).unwrap().trim());
    let named: Vec<&str> = named.map(|name| name.trim_start_matches("fn ")).collect();
    let four = [
        "of_a_task",
        "that_it_goes_on",
        "put_ahead_by_the_person",
        "of_a_repair",
    ];
    assert_eq!(
        named, four,
        "docs/VISION.md names what Usta sends by itself"
    );
    let fields = text
        .lines()
        .filter(|line| line.contains("pub(crate) text:"));
    assert_eq!(fields.count(), 0, "nobody makes them from outside");
}

fn pasted(text: &str) -> String {
    format!("\u{1b}[200~{text}\u{1b}[201~")
}

#[tokio::test(flavor = "multi_thread")]
async fn the_agent_hears_only_what_was_put_ahead() {
    let mut yard = Yard::opens().await;
    let chat = yard.begins_a_chat().await;
    let checked = QueueDraft {
        check: TaskCheck::Own("grep -q total result.txt".to_owned()),
        ..yard.draft("write the total")
    };
    let falls = yard.adds(yard.draft("this will crash")).await;
    let checked = yard.adds(checked).await;
    yard.is_in(falls, QueueStep::Done).await;
    yard.is_in(checked, QueueStep::Done).await;
    let uses = yard.adds(yard.draft("this uses the plan")).await;
    let kept = yard.is_in(uses, QueueStep::Limited).await;
    assert_eq!(kept.reason, Some(QueueReason::Reserve));
    yard.asks(QueueDo::SpendReserve).await;
    yard.is_in(uses, QueueStep::Done).await;
    let words = Unsent {
        queued: vec!["and one from the chat".to_owned()],
        ..Unsent::default()
    };
    yard.keeps(1, chat.id, words).await;
    let Yard { house, window, .. } = yard;
    drop(window);
    let raw = house.folder.path().join("raw");
    let heard = || fs::read_to_string(&raw).unwrap_or_default();
    let begun = Instant::now();
    while !heard().contains("from the chat") {
        assert!(begun.elapsed() < PATIENCE, "{}", heard());
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let mut lines: Vec<String> = heard().lines().map(str::to_owned).collect();
    let mut expected = [
        "this will crash",
        "continue",
        "write the total",
        "this uses the plan",
        "continue",
        "and one from the chat",
    ]
    .map(pasted);
    lines.sort_unstable();
    expected.sort_unstable();
    assert_eq!(lines, expected, "not a byte more");
    let store = Store::open(&house.folder.path().join("usta.db")).unwrap();
    let begun = Instant::now();
    loop {
        let sends = store.sends().unwrap();
        if sends.len() == lines.len() && sends.iter().all(|it| it.state == SendState::Heard) {
            break;
        }
        assert!(begun.elapsed() < PATIENCE, "{sends:#?}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[test]
fn the_papers_name_what_usta_starts_by_itself() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/VISION.md");
    let vision = fs::read_to_string(docs).unwrap();
    let rule = "the next task of the queue, as the person wrote it, also at the hours of a \
schedule the person set";
    assert!(vision.contains(rule), "docs/VISION.md lost the rule");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_schedule_says_only_what_the_person_wrote_and_nothing_once_it_is_off() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.schedules("check the dependencies").await;
    time::goes_ahead_for_all(TimeDelta::minutes(12));
    yard.run_of(id, QueueStep::Done, &[]).await;
    let file = yard.at("raw");
    let raw = || fs::read_to_string(&file).unwrap_or_default();
    let once = format!("{}\n", pasted("check the dependencies"));
    assert_eq!(raw(), once, "not a byte more");
    let off = QueueDo::Routine(RoutineDo::Turn(id, false));
    yard.window.says(ToHost::Queue(QueueAsk::new(off))).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let begun = Instant::now();
    while store.routines().unwrap()[0].is_on {
        assert!(begun.elapsed() < PATIENCE, "it is still on");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    time::goes_ahead_for_all(TimeDelta::days(2));
    tokio::time::sleep(Duration::from_secs(6)).await;
    assert_eq!(raw(), once, "and nothing once it is off");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_quiet_usta_says_nothing() {
    let mut yard = Yard::opens().await;
    let mut limited = yard.begins_a_chat().await;
    let mut cut = yard.begins_a_chat().await;
    let begun = Instant::now();
    while yard.read("started").lines().count() < 2 {
        assert!(begun.elapsed() < PATIENCE, "the agents do not stand");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let mut limit = Trouble::new(Cause::Limit(Limit::FiveHour));
    limit.resets_at = Some(time::now() - TimeDelta::minutes(5));
    limited.trouble = Some(limit);
    cut.trouble = Some(Trouble::new(Cause::ServerFault));
    for session in [limited, cut] {
        yard.house.bus.publish(BusEvent::Session(Arc::new(session)));
    }
    let Yard { house, window, .. } = yard;
    drop(window);
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert!(!house.folder.path().join("raw").exists(), "not a byte");
}
