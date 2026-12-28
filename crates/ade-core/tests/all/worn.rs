use ade_core::worn::{INKS, SHAPES};
use ade_core::{AgentStatus, Store, TaskSession, Worn};
use chrono::{TimeDelta, Utc};
use rusqlite::Connection;
use serde::Deserialize;

const SCHEMA_OF_0_11_0: u32 = 22;
const READ_BY_0_11_0: &str = "SELECT id, title, prompt, project_root, branch, slot, stage, \
     agent_status, gate_status, permission_mode, diff_added, diff_removed, diff_files, created_at, \
     updated_at, project_id, agent, model, activity, attention, tasks, context_used, \
     context_window, plan_five_hour, plan_weekly, agent_session, transcript, effort, orchestrates, \
     trouble, plan_five_hour_resets, plan_weekly_resets, activity_fact, attention_fact, rested_at, \
     strangers, phone_wanted, phone_seen_at, guest, given_title, archived, seen_at FROM sessions";

#[derive(Debug, Deserialize)]
struct SessionBefore {
    title: String,
    agent_status: AgentStatus,
}

fn begun(minutes_ago: i64, title: &str) -> TaskSession {
    let since = Utc::now() - TimeDelta::minutes(minutes_ago);
    TaskSession::new(title, "", "/work/harbor")
        .with_agent_status(AgentStatus::Working)
        .with_timestamps(since, since)
}

fn six_living() -> Vec<TaskSession> {
    let mut living: Vec<TaskSession> = Vec::new();
    for at in 0..6 {
        let mut session = begun(60 - at, &format!("Session {at}"));
        session.sign = Some(Worn::handed_out(&living));
        living.push(session);
    }
    living
}

#[test]
fn six_living_sessions_wear_six_colours_and_six_shapes() {
    let living = six_living();
    let worn: Vec<Worn> = living.iter().map(Worn::of).collect();
    for (at, one) in worn.iter().enumerate() {
        for other in &worn[at + 1..] {
            assert_ne!(one.ink, other.ink, "{worn:?}");
            assert_ne!(one.dots, other.dots, "{worn:?}");
        }
        assert!(one.ink < INKS && one.dots < SHAPES);
    }
    assert_eq!(
        worn[0],
        Worn { ink: 0, dots: 0 },
        "the first takes the first"
    );
}

#[test]
fn the_seventh_takes_the_colour_that_was_taken_longest_ago() {
    let mut living = six_living();
    let seventh = Worn::handed_out(&living);
    assert_eq!(seventh.ink, Worn::of(&living[0]).ink);
    assert_eq!(seventh.dots, 6, "a shape nobody wears is still there");
    living[2].agent_status = AgentStatus::Done;
    let freed = Worn::handed_out(&living);
    assert_eq!(
        freed.ink,
        Worn::of(&living[2]).ink,
        "an ended one gives its own back"
    );
    let mut twelve = living.clone();
    for at in 6..12 {
        let mut session = begun(40 - at, "More");
        session.sign = Some(Worn::handed_out(&twelve));
        twelve.push(session);
    }
    let living = twelve.iter().filter(|session| session.is_active());
    let pairs: std::collections::HashSet<Worn> = living.clone().map(Worn::of).collect();
    assert_eq!(
        pairs.len(),
        living.count(),
        "no two that live wear the same pair"
    );
    assert_eq!(pairs.len(), 11);
}

#[test]
fn a_session_without_a_kept_sign_wears_the_one_of_its_id_and_only_a_living_one_is_owed_one() {
    let old = begun(600, "From the version before");
    assert_eq!(old.sign, None);
    assert_eq!(Worn::of(&old), Worn::by_its_id(old.id));
    assert_eq!(Worn::of(&old), Worn::of(&old.clone()));
    assert!(Worn::is_owed_to(&begun(0, "New")));
    let mut ended = begun(0, "Ended");
    ended.agent_status = AgentStatus::Done;
    assert!(
        !Worn::is_owed_to(&ended),
        "what has ended takes no colour from the living"
    );
    let mut signed = begun(0, "Signed");
    signed.sign = Some(Worn { ink: 3, dots: 7 });
    assert!(!Worn::is_owed_to(&signed), "a sign is given once");
    let mut heard_again = begun(0, "Signed");
    heard_again.sign = Some(Worn { ink: 1, dots: 1 });
    heard_again.keep_marks(&signed);
    assert_eq!(heard_again.sign, signed.sign, "what was kept stays");
}

#[test]
fn the_sign_is_kept_beside_the_sessions_and_the_version_before_reads_them_as_it_did() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut session = begun(0, "Uneven splits");
    session.sign = Some(Worn { ink: 4, dots: 9 });
    let plain = begun(5, "Plain");
    {
        let store = Store::open(&file).unwrap();
        store.upsert_session(&plain).unwrap();
        store.keep_marks(&session).unwrap();
        let mut other = session.clone();
        other.sign = Some(Worn { ink: 0, dots: 0 });
        store.keep_marks(&other).unwrap();
    }
    let store = Store::open(&file).unwrap();
    let kept = store.session(session.id).unwrap().unwrap();
    assert_eq!(
        kept.sign, session.sign,
        "after a restart, and the first one stays"
    );
    let old = store.session(plain.id).unwrap().unwrap();
    assert_eq!(old.sign, None, "a row from before has none");
    let restored = Worn::as_it_was_kept(old);
    assert_eq!(restored.sign, Some(Worn::by_its_id(plain.id)));
    assert!(
        !Worn::is_owed_to(&restored),
        "what comes back from the store wears its id"
    );
    let again = Worn::as_it_was_kept(store.session(session.id).unwrap().unwrap());
    assert_eq!(again.sign, session.sign, "and a kept sign is not touched");
    drop(store);

    let before = Connection::open(&file).unwrap();
    let version: u32 = before
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_OF_0_11_0, "0.11.0 opens this file");
    let columns: Vec<String> = before
        .prepare("SELECT name FROM pragma_table_info('sessions')")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(!columns.iter().any(|name| name == "sign"), "{columns:?}");
    let read: Vec<String> = before
        .prepare(READ_BY_0_11_0)
        .unwrap()
        .query_map([], |row| row.get(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(read.len(), 2, "{read:?}");
    let told = serde_json::to_value(&session).unwrap();
    assert_eq!(told["sign"], serde_json::json!({ "ink": 4, "dots": 9 }));
    let heard: SessionBefore = serde_json::from_value(told.clone()).unwrap();
    assert_eq!(heard.title, "Uneven splits");
    assert_eq!(heard.agent_status, AgentStatus::Working);
    let unsigned = serde_json::to_value(&plain).unwrap();
    assert_eq!(
        unsigned.get("sign"),
        None,
        "a session without one says nothing"
    );
    let back: TaskSession = serde_json::from_value(unsigned).unwrap();
    assert_eq!(back.sign, None);

    let store = Store::open(&file).unwrap();
    store.delete_session(session.id).unwrap();
    drop(store);
    let left: u32 = before
        .query_row("SELECT COUNT(*) FROM session_signs", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 0, "a deleted session leaves no sign behind");
}
