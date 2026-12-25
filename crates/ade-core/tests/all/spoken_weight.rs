use std::env;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ade_core::{
    BusEvent, Hearing, Stage, Store, TaskSession, TraceEvent, TraceKind, TracePayload, time,
};
use chrono::TimeDelta;

const MEASURED: &str = "USTA_MEASURED_STORE";
const AT_ONCE: usize = 100;
const TIMES: usize = 40;
const TALKS: usize = 200;
const EVENTS_IN_A_TALK: usize = 500;
const WORDS: [&str; 24] = [
    "server",
    "сервере",
    "tests",
    "тесты",
    "the",
    "harbour",
    "корзина",
    "screen",
    "экран",
    "button",
    "кнопка",
    "payment",
    "оплата",
    "ledger",
    "отчёт",
    "report",
    "файлдар",
    "boat",
    "парус",
    "commit",
    "ветка",
    "branch",
    "limit",
    "лимит",
];

fn bytes_of(file: &Path) -> u64 {
    file.metadata().map_or(0, |known| known.len())
}

fn hears(store: &Store) {
    let (mut hearing, mut pages, mut slowest) = (Hearing::default(), 0, Duration::ZERO);
    let began = Instant::now();
    loop {
        let page = Instant::now();
        if !store.hear_older(&mut hearing, AT_ONCE).unwrap() {
            break;
        }
        slowest = slowest.max(page.elapsed());
        pages += 1;
    }
    println!(
        "{} events heard in {:?}, {pages} pages, the slowest {slowest:?}",
        hearing.events,
        began.elapsed()
    );
}

fn finds(store: &Store, typed: &str) -> String {
    let mut took: Vec<Duration> = Vec::with_capacity(TIMES);
    let mut found = 0;
    for _ in 0..TIMES {
        let began = Instant::now();
        found = store.find_spoken(typed, 21).unwrap().len();
        took.push(began.elapsed());
    }
    took.sort();
    let (middle, last) = (took[TIMES / 2], took[TIMES * 95 / 100]);
    format!("{found:3} talks, median {middle:?}, p95 {last:?}")
}

fn measures(file: &Path) {
    let before = bytes_of(file);
    let began = Instant::now();
    let store = Store::open(file).unwrap();
    println!("opened in {:?}, {before} bytes", began.elapsed());
    hears(&store);
    for typed in ["s", "the", "test", "сер", "экран", "test server", "zzzz"] {
        println!("  {typed:12} {}", finds(&store, typed));
    }
    drop(store);
    println!("{before} bytes became {}", bytes_of(file));
}

#[test]
#[ignore = "measures the copy of a real store that USTA_MEASURED_STORE names, and prints numbers only"]
fn how_fast_the_words_of_a_real_store_are_found() {
    measures(&PathBuf::from(env::var_os(MEASURED).expect(MEASURED)));
}

#[test]
#[ignore = "measures a made up store of 100 000 events"]
fn how_fast_the_words_of_a_large_store_are_found() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let from = time::now() - TimeDelta::days(90);
    let began = Instant::now();
    for talk in 0..TALKS {
        let session = TaskSession::new(format!("Talk {talk}"), "", "/work/shop");
        let mut all = vec![BusEvent::Session(session.clone().into())];
        all.extend((0..EVENTS_IN_A_TALK).map(|at| {
            let number = talk * EVENTS_IN_A_TALK + at;
            let kind = match at % 5 {
                0 => TraceKind::Message,
                _ => TraceKind::Command,
            };
            let words = (0..60).map(|word| WORDS[(number * 7 + word * word) % WORDS.len()]);
            let text = format!("{} n{number}", words.collect::<Vec<_>>().join(" "));
            let payload = match kind {
                TraceKind::Message => TracePayload::Text { text },
                _ => TracePayload::Command {
                    command: text,
                    exit_code: Some(0),
                    output: "ok".repeat(200),
                },
            };
            let when = from + TimeDelta::seconds(i64::try_from(number).unwrap() * 60);
            let event = TraceEvent::new(session.id, Stage::Direct, "claude", kind, "Ran it");
            BusEvent::Trace(
                event
                    .with_payload(payload)
                    .with_timestamps(when, Some(when))
                    .into(),
            )
        }));
        store.record(&all).unwrap();
    }
    println!(
        "{} events kept in {:?}",
        TALKS * EVENTS_IN_A_TALK,
        began.elapsed()
    );
    for typed in ["s", "the", "тест", "экран", "test server", "n99999", "zzzz"] {
        println!("  {typed:12} {}", finds(&store, typed));
    }
}
