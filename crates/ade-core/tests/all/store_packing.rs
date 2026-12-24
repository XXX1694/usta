use std::env;
use std::path::Path;
use std::process::{self, Command};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ade_core::{
    BusEvent, Packing, Project, SessionId, Stage, Store, TaskSession, TraceEvent, TraceKind,
    TracePayload, time,
};
use chrono::{DateTime, TimeDelta, Utc};

const DIES: &str = "USTA_TEST_DIES_WHILE_PACKING";

fn days_ago(days: i64) -> DateTime<Utc> {
    time::now() - TimeDelta::days(days)
}

fn ran(session: SessionId, number: usize, command: &str, output: String) -> TraceEvent {
    let at = days_ago(90) + TimeDelta::seconds(i64::try_from(number).unwrap());
    TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::Command,
        "Ran it",
    )
    .with_payload(TracePayload::Command {
        command: command.to_owned(),
        exit_code: Some(0),
        output,
    })
    .with_timestamps(at, Some(at))
}

fn talk(number: usize) -> String {
    format!("тест {number} passed: all is well, nothing to see here\n").repeat(1 + number % 90)
}

fn noise(number: usize) -> String {
    let mut seed = number as u64 + 1;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        char::from(33 + u8::try_from(seed % 90).unwrap())
    };
    (0..700).map(|_| next()).collect()
}

fn session(store: &Store, updated_at: DateTime<Utc>, events: usize) -> SessionId {
    let project = Project::new(format!("{updated_at}"), format!("/work/{updated_at}"));
    let mut session = TaskSession::new("Shop", "", "/work/shop").with_project(project.id);
    session.updated_at = updated_at;
    store.upsert_project(&project).unwrap();
    store.upsert_session(&session).unwrap();
    let told: Vec<_> = (0..events)
        .map(|number| match number % 10 {
            0 => ran(session.id, number, "git commit -m done", talk(number)),
            1 => ran(session.id, number, "noise", noise(number)),
            2 => ran(session.id, number, "true", String::new()),
            _ => ran(session.id, number, "cargo test", talk(number)),
        })
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    store.record(&told).unwrap();
    session.id
}

fn packs_all(store: &Store) -> Packing {
    let mut packing = Packing::default();
    while store.pack_old_details(time::now(), &mut packing).unwrap() {}
    packing
}

#[test]
fn what_is_packed_reads_as_before_and_weighs_less() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let old = session(&store, days_ago(31), 1_000);
    let fresh = session(&store, days_ago(29), 200);
    let projects: Vec<_> = store.projects().unwrap().iter().map(|it| it.id).collect();
    let told = |store: &Store| {
        let commands: Vec<_> = projects.iter().map(|id| store.git_commands(*id)).collect();
        let commands: Result<Vec<_>, _> = commands.into_iter().collect();
        (
            store.trace_events(old).unwrap(),
            store.trace_events(fresh).unwrap(),
            commands.unwrap(),
        )
    };
    let before = told(&store);
    assert!(!before.2.iter().any(Vec::is_empty));
    let size = store.size(time::now()).unwrap();

    let packing = packs_all(&store);

    assert!(told(&store) == before, "nothing is lost");
    assert!(packing.events > 800 && packing.events < 950, "{packing:?}");
    assert!(packing.after * 3 < packing.before, "{packing:?}");
    let packed = store.size(time::now()).unwrap();
    assert!(
        packed.old_details * 2 < size.old_details,
        "{size:?} {packed:?}"
    );
    assert_eq!(packs_all(&store).events, 0, "it is done once");
}

#[test]
fn a_session_that_went_on_is_packed_again_when_it_is_old_again() {
    time::hold(time::now());
    let store = Store::open_in_memory().unwrap();
    let id = session(&store, days_ago(60), 100);
    assert!(packs_all(&store).events > 0);
    let mut known = store.session(id).unwrap().unwrap();
    let late = ran(id, 500, "cargo test", talk(80));
    store.upsert_trace_event(&late).unwrap();
    assert_eq!(packs_all(&store).events, 0);
    known.updated_at = time::now();
    store.upsert_session(&known).unwrap();
    assert_eq!(packs_all(&store).events, 0);
    let later = time::now() + TimeDelta::days(31);
    let mut packing = Packing::default();
    while store.pack_old_details(later, &mut packing).unwrap() {}
    assert_eq!(packing.events, 1);
    assert_eq!(store.trace_events(id).unwrap().last(), Some(&late));
}

#[test]
fn a_kill_while_packing_loses_nothing() {
    if let Some(file) = env::var_os(DIES) {
        let store = Arc::new(Store::open(Path::new(&file)).unwrap());
        let packs = Arc::clone(&store);
        let mut packing = Packing::default();
        while packing.events < 500 {
            packs.pack_old_details(time::now(), &mut packing).unwrap();
        }
        thread::spawn(move || packs_all(&packs));
        thread::sleep(Duration::from_millis(3));
        process::abort();
    }
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let old = session(&store, days_ago(40), 3_000);
    let before = store.trace_events(old).unwrap();
    drop(store);
    let killed = Command::new(env::current_exe().unwrap())
        .args(["--exact", thread::current().name().unwrap()])
        .env(DIES, &file)
        .output()
        .unwrap();
    assert_eq!(killed.status.code(), None, "it dies by a signal");

    let store = Store::open(&file).unwrap();
    assert!(store.trace_events(old).unwrap() == before);
    let rest = packs_all(&store).events;
    assert!(rest > 0 && rest < 2_400, "it goes on where it was: {rest}");
    assert!(store.trace_events(old).unwrap() == before);
}

#[test]
fn space_that_is_free_goes_back_to_the_disk() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let old = session(&store, days_ago(40), 9_000);
    let before = store.trace_events(old).unwrap();
    assert!(!store.give_space_back().unwrap(), "there is none yet");
    packs_all(&store);
    drop(store);
    let store = Store::open(&file).unwrap();
    let whole = store.size(time::now()).unwrap().history;
    assert!(
        store.give_space_back().unwrap(),
        "the next start knows of it"
    );
    assert!(!store.give_space_back().unwrap(), "it is done once");
    let left = store.size(time::now()).unwrap().history;
    assert!(left * 10 < whole * 6, "{whole} {left}");
    assert_eq!(file.metadata().unwrap().len(), left);
    assert!(store.trace_events(old).unwrap() == before);
}

#[test]
fn space_inside_the_pages_is_not_forgotten_by_the_next_start() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let old = session(&store, days_ago(40), 0);
    let told: Vec<_> = (0..8_000)
        .map(|number| ran(old, number, "cargo test", "all is well\n".repeat(100)))
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    store.record(&told).unwrap();
    assert!(!store.give_space_back().unwrap());
    packs_all(&store);
    drop(store);

    let store = Store::open(&file).unwrap();
    assert_eq!(packs_all(&store).events, 0);
    let whole = store.size(time::now()).unwrap().history;
    assert!(store.give_space_back().unwrap());
    let left = store.size(time::now()).unwrap().history;
    assert!(left * 2 < whole, "{whole} {left}");
}
