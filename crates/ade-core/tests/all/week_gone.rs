use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::week::{Opened, Week, WeekAsk};
use ade_core::{Stage, Store, StoreTrouble, TaskSession, TraceEvent, TraceKind, TracePayload};
use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use rusqlite::{Connection, OpenFlags};

const LOG: &str = "usta.db-wal";
const SHORT: &str = "The panel jumped at every tab";
const LONG_ENDS_IN: &str = "and the queue forgot the order I gave it";
const STAYS: &str = "Nothing this week";
const COUNTED: &str = "2026-12-28editor";
const A_GROWN_HISTORY: u64 = 64 * 1024 * 1024;
const A_FULL_LOG: u64 = 3 * 1024 * 1024;
const A_MOMENT: Duration = Duration::from_millis(500);

fn noon(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 12, 0, 0).unwrap()
}

fn long_words() -> String {
    format!("{} {LONG_ENDS_IN}", "Вкладка прыгала. ".repeat(200))
}

fn files_under(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap().flatten() {
        match entry.path() {
            deeper if deeper.is_dir() => found.extend(files_under(&deeper)),
            file => found.push(file),
        }
    }
    found
}

fn holding(folder: &Path, words: &str) -> Vec<String> {
    let files = files_under(folder).into_iter();
    let holds = |file: &PathBuf| {
        let written = fs::read(file).unwrap_or_default();
        let mut parts = written.windows(words.len());
        parts.any(|part| part == words.as_bytes())
    };
    let names = files.filter(holds).map(|file| {
        let name = file.strip_prefix(folder).unwrap();
        name.to_string_lossy().into_owned()
    });
    let mut names: Vec<String> = names.collect();
    names.sort();
    names
}

fn answers(store: &Store, at: DateTime<Utc>, words: &str) {
    let words = words.into();
    let ask = WeekAsk::Answered { at, words };
    store.keeps_of_the_week(&ask).unwrap();
}

fn written_open(file: &Path) -> Store {
    let store = Store::open(file).unwrap();
    answers(&store, noon(14), SHORT);
    answers(&store, noon(21), &long_words());
    answers(&store, noon(28), STAYS);
    let week = Week::of(noon(28), &Utc);
    let opened = Opened::Editor;
    let counted = WeekAsk::Opened { week, opened };
    store.keeps_of_the_week(&counted).unwrap();
    store
}

fn a_way_back(store: &Store, file: &Path) -> String {
    let taken = Utc::now() - TimeDelta::days(1);
    let schema = store.schema_version().unwrap() - 1;
    let name = format!(
        "copies/usta-v{schema}-{}.db",
        taken.format("%Y%m%d-%H%M%S-%3f")
    );
    let copy = file.with_file_name(&name);
    fs::create_dir_all(copy.parent().unwrap()).unwrap();
    let beside = Connection::open(file).unwrap();
    beside
        .execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
        .unwrap();
    name
}

fn length_of_the_log(folder: &Path) -> u64 {
    fs::metadata(folder.join(LOG)).map_or(0, |log| log.len())
}

#[test]
fn what_is_forgotten_stands_in_no_file_while_the_history_stays_open() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = written_open(&file);
    let way_back = a_way_back(&store, &file);
    for kept in [SHORT, LONG_ENDS_IN, STAYS, COUNTED] {
        let found = holding(folder.path(), kept);
        let read = [&way_back, LOG].map(|read| found.iter().any(|name| name == read));
        assert_eq!(read, [true, true], "{kept} is read: {found:?}");
    }

    let one = WeekAsk::ForgetAnswer { at: noon(14) };
    store.keeps_of_the_week(&one).unwrap();
    assert_eq!(holding(folder.path(), SHORT), [""; 0], "one answer");
    assert_eq!(length_of_the_log(folder.path()), 0);
    assert!(!holding(folder.path(), STAYS).is_empty(), "the others stay");
    assert!(!holding(folder.path(), LONG_ENDS_IN).is_empty());

    store.keeps_of_the_week(&WeekAsk::ForgetAnswers).unwrap();
    for gone in [LONG_ENDS_IN, STAYS, "Вкладка прыгала"] {
        assert_eq!(holding(folder.path(), gone), [""; 0], "all answers: {gone}");
    }
    assert!(!holding(folder.path(), COUNTED).is_empty(), "numbers stay");

    store.keeps_of_the_week(&WeekAsk::ForgetOpened).unwrap();
    assert_eq!(holding(folder.path(), COUNTED), [""; 0], "the numbers");
    assert_eq!(length_of_the_log(folder.path()), 0);
    assert!(folder.path().join(&way_back).exists(), "the way back stays");
    assert!(store.answers_of_the_weeks().unwrap().is_empty());
    assert!(store.opened_by_week().unwrap().is_empty());
}

fn reads_on(file: &Path) -> Connection {
    let reader = Connection::open(file).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let kept: i64 = reader
        .query_row("SELECT count(*) FROM week_answers", [], |row| row.get(0))
        .unwrap();
    assert_eq!(kept, 3);
    reader
}

fn rows_seen_anew(file: &Path) -> i64 {
    let beside = Connection::open(file).unwrap();
    let count = "SELECT count(*) FROM week_answers";
    beside.query_row(count, [], |row| row.get(0)).unwrap()
}

#[test]
fn a_forgetting_waits_for_whoever_still_reads_and_empties_the_log_after_them() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = written_open(&file);
    let reader = reads_on(&file);
    let one = WeekAsk::ForgetAnswer { at: noon(14) };
    thread::scope(|scope| {
        let forgetting = scope.spawn(|| store.keeps_of_the_week(&one));
        while rows_seen_anew(&file) == 3 {
            thread::yield_now();
        }
        assert!(
            !forgetting.is_finished(),
            "it does not call an answer forgotten that the log still holds"
        );
        let still = holding(folder.path(), SHORT);
        assert!(still.contains(&LOG.to_owned()), "{still:?}");
        reader.execute_batch("ROLLBACK").unwrap();
        forgetting.join().unwrap().unwrap();
    });
    assert_eq!(holding(folder.path(), SHORT), [""; 0]);
    assert_eq!(length_of_the_log(folder.path()), 0);
}

#[test]
fn a_forgetting_that_cannot_empty_the_log_says_so_and_the_next_one_ends_it() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = written_open(&file);
    let reader = reads_on(&file);
    let one = WeekAsk::ForgetAnswer { at: noon(14) };
    let refused = store.keeps_of_the_week(&one).unwrap_err();
    assert_eq!(refused.trouble(), StoreTrouble::Busy, "{refused}");
    let still = holding(folder.path(), SHORT);
    assert!(still.contains(&LOG.to_owned()), "{still:?}");
    drop(reader);
    store.keeps_of_the_week(&one).unwrap();
    assert_eq!(holding(folder.path(), SHORT), [""; 0]);
    assert_eq!(length_of_the_log(folder.path()), 0);
}

fn talks_of(copy: &Connection) -> Vec<String> {
    let mut asked = copy.prepare("SELECT title FROM sessions").unwrap();
    let told = asked.query_map([], |row| row.get(0)).unwrap();
    told.map(Result::unwrap).collect()
}

fn looks_into(copy: &Path) -> Connection {
    Connection::open_with_flags(copy, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

#[test]
fn a_way_back_that_somebody_reads_stays_whole_and_the_next_forgetting_ends_it() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = written_open(&file);
    let talk = TaskSession::new("Totals", "", "/work/harbor");
    store.upsert_session(&talk).unwrap();
    let way_back = a_way_back(&store, &file);
    let copy = folder.path().join(&way_back);
    let reader = looks_into(&copy);
    reader.execute_batch("BEGIN").unwrap();
    assert_eq!(talks_of(&reader), ["Totals"]);
    let forgettings = [
        WeekAsk::ForgetAnswer { at: noon(14) },
        WeekAsk::ForgetAnswers,
        WeekAsk::ForgetOpened,
    ];

    for ask in &forgettings {
        let told = store.keeps_of_the_week(ask);
        let told = told.map_err(|refused| refused.trouble());
        assert_eq!(told, Err(StoreTrouble::Busy), "{ask:?}");
    }
    assert!(copy.exists(), "the way back stays");
    assert_eq!(talks_of(&reader), ["Totals"], "with its talk");
    for kept in [SHORT, LONG_ENDS_IN, STAYS, COUNTED] {
        let found = holding(folder.path(), kept);
        assert!(found.contains(&way_back), "{kept} is in {found:?}");
    }
    assert_eq!(rows_seen_anew(&file), 3, "no answer left the history");
    assert_eq!(store.answers_of_the_weeks().unwrap().len(), 3);
    assert_eq!(store.opened_by_week().unwrap().len(), 1);

    reader.execute_batch("ROLLBACK").unwrap();
    for ask in &forgettings {
        store.keeps_of_the_week(ask).unwrap();
    }
    for gone in [SHORT, LONG_ENDS_IN, STAYS, COUNTED] {
        assert_eq!(holding(folder.path(), gone), [""; 0], "{gone}");
    }
    assert_eq!(talks_of(&looks_into(&copy)), ["Totals"]);
    assert!(store.answers_of_the_weeks().unwrap().is_empty());
}

#[test]
fn a_way_back_that_cannot_be_opened_stays_and_the_forgetting_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let talk = TaskSession::new("Totals", "", "/work/harbor");
    store.upsert_session(&talk).unwrap();
    let copy = folder.path().join(a_way_back(&store, &file));
    answers(&store, noon(14), SHORT);
    let is_open_to = |mode| fs::set_permissions(&copy, fs::Permissions::from_mode(mode)).unwrap();
    let one = WeekAsk::ForgetAnswer { at: noon(14) };

    is_open_to(0o000);
    let told = store.keeps_of_the_week(&one);
    let told = told.map_err(|refused| refused.trouble());
    assert_eq!(told, Err(StoreTrouble::Busy));
    assert!(copy.exists(), "the way back stays");
    assert_eq!(rows_seen_anew(&file), 1, "the answer stays to be forgotten");

    is_open_to(0o600);
    store.keeps_of_the_week(&one).unwrap();
    assert_eq!(talks_of(&looks_into(&copy)), ["Totals"]);
    assert_eq!(holding(folder.path(), SHORT), [""; 0]);
    assert!(store.answers_of_the_weeks().unwrap().is_empty());
}

fn a_run_of_tests(store: &Store, session: &TaskSession) {
    let said = TracePayload::Command {
        command: "cargo test".to_owned(),
        exit_code: Some(0),
        output: "test result: ok. 214 passed; 0 failed\n".repeat(256),
    };
    let ran = TraceEvent::new(session.id, Stage::Direct, "", TraceKind::Command, "Ran");
    store.upsert_trace_event(&ran.with_payload(said)).unwrap();
}

#[test]
fn an_agent_writes_on_while_a_forgetting_waits_for_whoever_reads_the_log() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = written_open(&file);
    let session = TaskSession::new("Shop", "", "/work/shop");
    store.upsert_session(&session).unwrap();
    let reader = reads_on(&file);
    let one = WeekAsk::ForgetAnswer { at: noon(14) };
    thread::scope(|scope| {
        let forgetting = scope.spawn(|| store.keeps_of_the_week(&one));
        while rows_seen_anew(&file) == 3 {
            thread::yield_now();
        }
        for _ in 0..3 {
            a_run_of_tests(&store, &session);
        }
        reader.execute_batch("ROLLBACK").unwrap();
        let told = forgetting.join().unwrap();
        let told = told.map_err(|refused| refused.trouble());
        assert_eq!(told, Ok(()), "it still tried when the agent was answered");
    });
    assert_eq!(holding(folder.path(), SHORT), [""; 0]);
    assert_eq!(length_of_the_log(folder.path()), 0);
}

#[test]
#[ignore = "holds a speed"]
fn sharp_a_forgetting_holds_a_grown_history_with_a_full_log_for_a_moment_only() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = written_open(&file);
    let session = TaskSession::new("Shop", "", "/work/shop");
    store.upsert_session(&session).unwrap();
    let whole = || fs::metadata(&file).unwrap().len();
    while whole() < A_GROWN_HISTORY {
        a_run_of_tests(&store, &session);
    }
    store.keeps_of_the_week(&WeekAsk::ForgetOpened).unwrap();
    while length_of_the_log(folder.path()) < A_FULL_LOG {
        a_run_of_tests(&store, &session);
    }
    let (whole, log) = (whole(), length_of_the_log(folder.path()));

    let begun = Instant::now();
    let one = WeekAsk::ForgetAnswer { at: noon(14) };
    store.keeps_of_the_week(&one).unwrap();
    let took = begun.elapsed();

    println!("a history of {whole} bytes with {log} in the log forgot in {took:?}");
    assert_eq!(length_of_the_log(folder.path()), 0);
    assert!(took < A_MOMENT, "{took:?}");
}
