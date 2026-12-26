use std::fs;

use ade_core::{Effort, ModelChoice, PermissionMode, Prefs, Store, TaskSession};
use rusqlite::Connection;

#[test]
fn a_model_is_recognised_by_its_display_name_and_by_its_id() {
    for (reported, expected) in [
        ("Opus 5.6", Some(ModelChoice::Opus)),
        ("claude-opus-5-6[1m]", Some(ModelChoice::Opus)),
        ("Sonnet", Some(ModelChoice::Sonnet)),
        ("claude-haiku-5-5", Some(ModelChoice::Haiku)),
        ("Fable 5.2", Some(ModelChoice::Fable)),
        ("codex", None),
        ("", None),
    ] {
        assert_eq!(ModelChoice::named(reported), expected, "{reported}");
    }
    for model in ModelChoice::ALL {
        assert_eq!(ModelChoice::named(model.label()), Some(model));
        assert_eq!(ModelChoice::named(model.alias()), Some(model));
    }
}

#[test]
fn an_effort_is_read_from_the_level_claude_code_reports() {
    for effort in Effort::ALL {
        assert_eq!(Effort::from_level(effort.level()), Some(effort));
        assert_eq!(
            serde_json::to_value(effort).unwrap(),
            serde_json::json!(effort.level())
        );
    }
    assert_eq!(Effort::from_level("ludicrous"), None);
    assert!(Effort::Low < Effort::Medium && Effort::Xhigh < Effort::Max);
}

#[test]
fn an_older_settings_file_gets_the_newest_opus_high_effort_and_an_orchestrator() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(
        &file,
        r#"{
  "option_as_meta": false,
  "terminal_font_size": 13.0,
  "system_notifications": true,
  "allow_device_tools": true,
  "default_mode": "plan",
  "reduce_motion": null
}"#,
    )
    .unwrap();

    let prefs = Prefs::load(&file).unwrap();

    assert_eq!(prefs.default_mode, PermissionMode::Plan);
    assert!(prefs.allow_device_tools);
    assert_eq!(prefs.default_model, ModelChoice::Opus);
    assert_eq!(prefs.default_effort, Effort::High);
    assert!(prefs.orchestrator);
}

#[test]
fn a_value_this_version_does_not_know_falls_back_without_losing_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(
        &file,
        r#"{ "option_as_meta": false, "default_model": "saga", "default_effort": 7, "orchestrator": "yes" }"#,
    )
    .unwrap();

    let prefs = Prefs::load(&file).unwrap();

    assert!(!prefs.option_as_meta);
    assert_eq!(prefs.default_model, ModelChoice::Opus);
    assert_eq!(prefs.default_effort, Effort::High);
    assert!(prefs.orchestrator);
}

#[test]
fn a_session_written_before_these_fields_is_not_an_orchestrator() {
    let mut written = serde_json::to_value(TaskSession::new("Old", "prompt", "/work")).unwrap();
    let fields = written.as_object_mut().unwrap();
    fields.remove("effort");
    fields.remove("orchestrates");

    let session: TaskSession = serde_json::from_value(written).unwrap();

    assert_eq!(session.effort, None);
    assert!(!session.orchestrates);
}

#[test]
fn the_store_keeps_the_effort_and_the_orchestrator_of_a_session() {
    let store = Store::open_in_memory().unwrap();
    let mut session = TaskSession::new("Plan it", "prompt", "/work")
        .with_effort(Effort::High)
        .orchestrating(true);
    store.upsert_session(&session).unwrap();
    assert_eq!(store.session(session.id).unwrap(), Some(session.clone()));

    session.effort = Some(Effort::Max);
    session.orchestrates = false;
    store.upsert_session(&session).unwrap();
    assert_eq!(store.session(session.id).unwrap(), Some(session));
}

#[test]
fn a_store_from_the_previous_version_opens_with_its_sessions_unchanged() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.sqlite");
    let session = TaskSession::new("Older", "prompt", "/work").with_model("Opus 5.5");
    Store::open(&path)
        .unwrap()
        .upsert_session(&session)
        .unwrap();
    {
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "DROP TABLE heard_words;
                 DROP TABLE heard_events;
                 DROP INDEX sessions_not_heard;
                 ALTER TABLE sessions DROP COLUMN heard;
                 ALTER TABLE sessions DROP COLUMN effort;
                 ALTER TABLE sessions DROP COLUMN orchestrates;
                 ALTER TABLE sessions DROP COLUMN given_title;
                 ALTER TABLE sessions DROP COLUMN archived;
                 ALTER TABLE sessions DROP COLUMN trouble;
                 ALTER TABLE sessions DROP COLUMN plan_five_hour_resets;
                 ALTER TABLE sessions DROP COLUMN plan_weekly_resets;
                 DROP INDEX trace_events_by_parent;
                 DROP INDEX trace_events_landmarks;
                 ALTER TABLE sessions DROP COLUMN packed_at;
                 ALTER TABLE sessions DROP COLUMN freed;
                 DROP INDEX trace_events_outputs;
                 DROP INDEX trace_events_git;
                 ALTER TABLE trace_events DROP COLUMN runs_git;
                 DROP TABLE variants;
                 DROP TABLE variant_groups;
                 DROP TABLE plan_steps;
                 DROP TABLE queue_sends;
                 DROP TABLE queue_runs;
                 DROP TABLE queue_tasks;
                 DROP TABLE queue_routines;
                 DROP TABLE queue_state;
                 DROP TABLE plan_seen;
                 ALTER TABLE trace_events DROP COLUMN fact;
                 ALTER TABLE sessions DROP COLUMN activity_fact;
                 ALTER TABLE sessions DROP COLUMN attention_fact;
                 ALTER TABLE sessions DROP COLUMN phone_wanted;
                 ALTER TABLE sessions DROP COLUMN phone_seen_at;
                 ALTER TABLE sessions DROP COLUMN rested_at;
                 ALTER TABLE sessions DROP COLUMN seen_at;
                 DROP TRIGGER deleted_session_commit;
                 DROP TABLE session_commits;
                 DROP TRIGGER deleted_session_unsent;
                 DROP TABLE unsent;
                 DROP TRIGGER deleted_session;
                 DROP TRIGGER deleted_session_event;
                 DROP TRIGGER deleted_session_activity;
                 DROP TRIGGER deleted_session_handoff;
                 DROP TABLE deleted_sessions;
                 DROP TABLE forge_prs;
                 DROP TABLE forge_watch;
                 DROP TABLE forge_repairs;
                 DROP TABLE issue_links;
                 DROP TABLE copy_ports;
                 ALTER TABLE sessions DROP COLUMN guest;
                 ALTER TABLE sessions DROP COLUMN strangers;",
            )
            .unwrap();
        connection.pragma_update(None, "user_version", 5).unwrap();
    }

    let store = Store::open(&path).unwrap();

    assert_eq!(store.schema_version().unwrap(), 22);
    let kept = store.session(session.id).unwrap().unwrap();
    assert_eq!(kept, session);
    assert_eq!(kept.effort, None);
    assert!(!kept.orchestrates);
}

#[test]
fn how_a_session_leads_its_team_comes_back_from_the_store() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    for (orchestrates, by_size) in [(false, false), (true, false), (true, true)] {
        let session = TaskSession::new("Cart", "", "/work/shop")
            .orchestrating(orchestrates)
            .choosing_the_team_by_size(by_size);
        store.upsert_session(&session).unwrap();
        let kept = store.session(session.id).unwrap().unwrap();
        assert_eq!(
            (kept.orchestrates, kept.team_by_size),
            (orchestrates, by_size)
        );
    }
}
