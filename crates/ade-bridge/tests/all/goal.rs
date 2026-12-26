use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use ade_bridge::{Entry, GoalNews, Tail};
use ade_core::goal::GoalEnd;
use ade_core::{BusEvent, TaskSession, time};
use serde_json::{Value, json};

use crate::support::{Rig, rig};

const CONDITION: &str = "the file done.txt exists in this folder and contains the word ready";
const REASON: &str = "The Write tool reported that done.txt was created with the content \
                      \"ready\". No limit applies to this condition.";

fn line(status: Value) -> Value {
    json!({
        "type": "attachment",
        "isSidechain": false,
        "timestamp": time::now().to_rfc3339(),
        "version": "2.1.358",
        "attachment": status,
    })
}

fn set() -> Value {
    let status = json!({
        "type": "goal_status", "met": false, "sentinel": true, "condition": CONDITION,
    });
    line(status)
}

fn met() -> Value {
    line(json!({
        "type": "goal_status", "met": true, "condition": CONDITION, "reason": REASON,
        "iterations": 1, "durationMs": 8_711, "tokens": 1_068,
    }))
}

fn append(path: &Path, line: &Value) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

fn news(line: &Value) -> Vec<Entry> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("talk.jsonl");
    append(&path, line);
    Tail::from_start(&path).read().unwrap()
}

fn end(line: &Value) -> GoalEnd {
    match news(line)[..] {
        [Entry::Goal(GoalNews::Ended(end))] => end,
        ref other => panic!("no end of a goal: {other:?}"),
    }
}

#[test]
fn only_a_goal_that_was_met_is_reached() {
    assert_eq!(news(&set()), [Entry::Goal(GoalNews::Set)]);
    let mut not_yet = met();
    not_yet["attachment"]["met"] = json!(false);
    assert_eq!(news(&not_yet), [Entry::Goal(GoalNews::GoesOn)]);
    let reached = end(&met());
    assert!(reached.is_reached);
    assert_eq!(reached.took_seconds, Some(8));
}

#[test]
fn a_goal_that_ended_in_another_way_is_no_victory() {
    for (name, value) in [("stop_rule", json!(true)), ("ended", json!("limit"))] {
        let mut limited = met();
        limited["attachment"][name] = value;
        assert!(!end(&limited).is_reached, "{name}");
    }
    let mut plain = met();
    plain["attachment"]["stop_rule"] = json!(false);
    assert!(end(&plain).is_reached, "it says that there was no limit");
    let mut older = met();
    older["version"] = json!("2.1.300");
    assert!(!end(&older).is_reached, "it could not say why it ended");
}

#[test]
fn a_word_about_a_goal_is_not_the_goal() {
    let mut helper = met();
    helper["isSidechain"] = json!(true);
    assert_eq!(news(&helper), []);
    let mut undated = met();
    undated["timestamp"] = Value::Null;
    assert_eq!(news(&undated), []);
    let said = json!({ "type": "user", "message": { "content": "what is goal_status?" } });
    assert_eq!(news(&said), []);
}

async fn tells(rig: &Rig, name: &str, talk: &Path, mut body: Value) {
    body["hook_event_name"] = json!(name);
    body["session_id"] = json!("0f6c1e9e-1111-4222-8333-444455556666");
    body["transcript_path"] = json!(talk);
    body["cwd"] = json!("/Users/dev/work/harbor");
    body["permission_mode"] = json!("default");
    let (route, body) = (format!("/notify/{name}"), body.to_string());
    assert_eq!(rig.send(&route, &body).await.0, 204);
}

fn ended(event: &BusEvent) -> Option<TaskSession> {
    match event {
        BusEvent::Session(session) if session.goal_end.is_some() => {
            Some(TaskSession::clone(session))
        }
        _ => None,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_verdict_written_after_the_last_hook_is_heard() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    let talk = folder.path().join("talk.jsonl");
    tells(&rig, "SessionStart", &talk, json!({ "source": "startup" })).await;
    let prompt = json!({ "prompt": format!("/goal {CONDITION}") });
    tells(&rig, "UserPromptSubmit", &talk, prompt).await;
    append(&talk, &set());
    tells(
        &rig,
        "Stop",
        &talk,
        json!({ "last_assistant_message": "Done." }),
    )
    .await;
    rig.quiet().await;
    assert_eq!(rig.latest_session().goal_end, None);
    append(&talk, &met());
    let heard = rig.until("the end of the goal", ended).await;
    assert!(heard.goal_end.unwrap().is_reached);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_old_victory_is_not_read_again_when_the_talk_is_picked_up() {
    let before = time::now() - chrono::Duration::minutes(3);
    for source in ["resume", "fork"] {
        let mut rig = rig().await;
        let folder = tempfile::tempdir().unwrap();
        let talk = folder.path().join("talk.jsonl");
        append(&talk, &set());
        let mut old = met();
        old["timestamp"] = json!(before.to_rfc3339());
        append(&talk, &old);
        tells(&rig, "SessionStart", &talk, json!({ "source": source })).await;
        let prompt = json!({ "prompt": "Now the receipts" });
        tells(&rig, "UserPromptSubmit", &talk, prompt).await;
        let stop = json!({ "last_assistant_message": "Done." });
        tells(&rig, "Stop", &talk, stop).await;
        rig.quiet().await;
        assert_eq!(rig.latest_session().goal_end, None, "{source}");
    }
}
