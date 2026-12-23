#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::time::Duration;

use ade_core::team::Member;
use ade_core::{
    AgentStatus, Delivery, EventId, Party, Picture, Standing, Teams, TraceEvent, TraceKind,
    TracePayload, WordKind,
};
use serde_json::{Value, json};

use support::{Rig, bash, by, fixture, rig, subagent};

const A: &str = "a0000000000000001";
const B: &str = "a0000000000000002";
const APART: Duration = Duration::from_millis(3);

async fn replayed(name: &str) -> Rig {
    let mut rig = rig().await;
    for step in fixture(name) {
        let path = rig.path(&step);
        assert_eq!(rig.send(&path, &step.body.to_string()).await.0, 204);
        tokio::time::sleep(APART).await;
    }
    rig.quiet().await;
    rig
}

fn picture(rig: &Rig) -> Picture {
    let teams = Teams::from_events(&rig.rows());
    assert_eq!(teams.all().len(), 1);
    teams.latest().unwrap().picture(ade_core::time::now())
}

fn member<'a>(picture: &'a Picture, agent: &str) -> &'a Member {
    let mut members = picture.members.iter();
    members.find(|it| it.agent_id() == Some(agent)).unwrap()
}

fn told(picture: &Picture) -> Vec<(WordKind, String, String)> {
    let named = |party: &Party| match party {
        Party::You => "you".to_owned(),
        Party::Main => "main".to_owned(),
        Party::Stranger(name) => format!("{name}?"),
        Party::Member(key) => match picture.member(*key).unwrap().agent_id() {
            Some(A) => "A".to_owned(),
            Some(B) => "B".to_owned(),
            other => format!("{other:?}"),
        },
    };
    let words = picture.words.iter();
    words
        .map(|word| (word.kind, named(&word.from), named(&word.to)))
        .collect()
}

fn letters(rig: &Rig) -> Vec<(String, Option<EventId>, Delivery)> {
    let rows = rig.rows().into_iter();
    rows.filter_map(|row| match row.payload {
        TracePayload::Letter {
            to,
            member,
            delivery,
            ..
        } => Some((to, member, delivery)),
        _ => None,
    })
    .collect()
}

fn expected(words: &[(WordKind, &str, &str)]) -> Vec<(WordKind, String, String)> {
    let words = words.iter();
    words
        .map(|(kind, from, to)| (*kind, (*from).to_owned(), (*to).to_owned()))
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn two_named_agents_that_write_to_each_other_are_told_as_it_was() {
    let rig = replayed("named_agents_talk.jsonl").await;
    let picture = picture(&rig);
    let (parser, docs) = (member(&picture, A), member(&picture, B));
    assert_eq!((parser.name(), docs.name()), (Some("parser"), Some("docs")));
    assert_eq!(parser.task(), "Parser reads calc.py, messages docs");
    assert_eq!(
        told(&picture),
        expected(&[
            (WordKind::Task, "main", "A"),
            (WordKind::Task, "main", "B"),
            (WordKind::Message, "A", "B"),
            (WordKind::Report, "A", "main"),
            (WordKind::Message, "B", "A"),
            (WordKind::Report, "B", "main"),
            (WordKind::Message, "A", "B"),
            (WordKind::Report, "A", "main"),
            (WordKind::Report, "B", "main"),
            (WordKind::Message, "main", "B"),
            (WordKind::Report, "B", "main"),
        ])
    );
    let went: Vec<Delivery> = letters(&rig).into_iter().map(|(.., went)| went).collect();
    let woke = Delivery::Woke;
    assert_eq!(went, [Delivery::Queued, woke.clone(), woke.clone(), woke]);
    assert_eq!((parser.rounds(), docs.rounds()), (2, 3));
    assert_eq!(parser.toll().unwrap().tokens, 69_123);
    assert_eq!(docs.toll().unwrap().tokens, 69_729);
    assert_eq!(docs.standing(), Standing::Done);
    assert!(docs.report().unwrap().1.starts_with("I added one line to"));
    let files: Vec<&str> = picture
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(files, ["/Users/dev/work/calc/README.md"]);
    assert!(rig.rows().iter().all(|row| !row.is_running()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_of_an_earlier_round_does_not_end_the_one_that_goes_on() {
    let mut rig = rig().await;
    let steps = fixture("named_agents_talk.jsonl");
    let is_the_edit = |body: &Value| body["tool_name"] == "Edit";
    let edit = steps
        .iter()
        .position(|step| is_the_edit(&step.body))
        .unwrap();
    for step in &steps[..edit] {
        let path = rig.path(step);
        rig.send(&path, &step.body.to_string()).await;
        tokio::time::sleep(APART).await;
    }
    assert_eq!(steps[edit - 1].event, "UserPromptSubmit", "the late note");
    rig.quiet().await;
    let seen = picture(&rig);
    let docs = member(&seen, B);
    assert!(docs.is_open(), "it was woken by the main agent");
    assert_eq!(docs.toll().unwrap().tokens, 69_084);
    let (_, still) = rig.stops("It is on it.", &[subagent(B)]).await;
    assert_eq!(still.activity.as_deref(), Some("1 subagent working"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_nobody_has_is_a_message_that_did_not_arrive() {
    let rig = replayed("nameless_agents_talk.jsonl").await;
    let picture = picture(&rig);
    assert_eq!(
        told(&picture),
        expected(&[
            (WordKind::Task, "main", "A"),
            (WordKind::Task, "main", "B"),
            (WordKind::Message, "A", "docs?"),
            (WordKind::Message, "B", "parser?"),
            (WordKind::Report, "A", "main"),
            (WordKind::Report, "B", "main"),
            (WordKind::Message, "main", "docs?"),
            (WordKind::Message, "main", "B"),
            (WordKind::Report, "B", "main"),
        ])
    );
    let lost = picture.words.iter().filter(|word| word.is_lost()).count();
    assert_eq!(lost, 3);
    assert_eq!(member(&picture, B).name(), None);
    let (to, member, _) = letters(&rig).pop().unwrap();
    assert_eq!(to, "general-purpose", "an id is not shown to the person");
    assert!(member.is_some());
}

fn launch(id: &str, input: Value) -> Value {
    json!({ "tool_name": "Agent", "tool_use_id": id, "tool_input": input })
}

fn launched(id: &str, input: Value, agent: &str) -> Value {
    let mut body = launch(id, input);
    body["tool_response"] =
        json!({ "isAsync": true, "status": "async_launched", "agentId": agent });
    body
}

fn stopped(said: &str) -> Value {
    json!({ "last_assistant_message": said, "background_tasks": [] })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_nested_agent_reports_to_the_one_that_launched_it() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Port it" }))
        .await;
    let task = |what: &str| json!({ "description": what, "run_in_background": true });
    rig.told("PreToolUse", launch("toolu_a", task("Lead the port")))
        .await;
    rig.told("PostToolUse", launched("toolu_a", task("Lead the port"), A))
        .await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told(
        "PreToolUse",
        by(A, launch("toolu_b", task("Port the parser"))),
    )
    .await;
    let inner = launched("toolu_b", task("Port the parser"), B);
    rig.told("PostToolUse", by(A, inner)).await;
    rig.told("SubagentStart", by(B, json!({}))).await;

    rig.told("SubagentStop", by(A, stopped("It is on it.")))
        .await;
    let seen = picture(&rig);
    assert!(member(&seen, A).is_open(), "it waits for its own");
    assert_eq!(
        member(&seen, B).launched_by(),
        member(&seen, A).key(),
        "nested under it"
    );

    rig.told("SubagentStop", by(B, stopped("Ported."))).await;
    let seen = picture(&rig);
    assert_eq!(member(&seen, B).report().unwrap().1, "Ported.");
    rig.told("SubagentStop", by(A, stopped("Both parts are in.")))
        .await;
    let seen = picture(&rig);
    assert_eq!(
        told(&seen)[2..],
        expected(&[
            (WordKind::Report, "B", "A"),
            (WordKind::Report, "A", "main")
        ])
    );
    assert!(seen.members.iter().all(|member| !member.is_open()));
    assert!(!seen.is_over(), "the turn of the main agent goes on");
    assert!(seen.at_rest().is_over());
}

#[tokio::test(flavor = "multi_thread")]
async fn two_agents_the_turn_waits_for_are_two_members_with_their_steps_and_cost() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    let task = |what: &str| json!({ "description": what, "subagent_type": "general-purpose" });
    for (call, what) in [("toolu_a", "Read the core"), ("toolu_b", "Read the tests")] {
        rig.told("PreToolUse", launch(call, task(what))).await;
    }
    for (agent, call) in [(A, "toolu_1"), (B, "toolu_2")] {
        rig.told("SubagentStart", by(agent, json!({}))).await;
        rig.told("PreToolUse", by(agent, bash(call, "ls"))).await;
        let mut done = bash(call, "ls");
        done["tool_response"] = json!({ "stdout": "a.rs", "stderr": "" });
        rig.told("PostToolUse", by(agent, done)).await;
    }
    for (agent, call, what) in [
        (A, "toolu_a", "Read the core"),
        (B, "toolu_b", "Read the tests"),
    ] {
        rig.told("SubagentStop", by(agent, stopped("Nothing odd.")))
            .await;
        let mut back = launch(call, task(what));
        back["tool_response"] = json!({
            "status": "completed", "agentId": agent, "totalTokens": 31_000,
            "totalToolUseCount": 1, "totalDurationMs": 4_000,
            "content": [{ "type": "text", "text": "Nothing odd." }],
        });
        rig.told("PostToolUse", back).await;
    }
    let seen = picture(&rig);
    assert_eq!(seen.members.len(), 2, "nobody is there twice");
    for (agent, task) in [(A, "Read the core"), (B, "Read the tests")] {
        let one = member(&seen, agent);
        assert_eq!((one.task(), one.steps()), (task, 1));
        assert_eq!(one.toll().unwrap().tokens, 31_000);
        assert_eq!(one.standing(), Standing::Done);
    }
    let reports = seen.words.iter();
    let reports = reports.filter(|word| word.kind == WordKind::Report);
    assert_eq!(reports.count(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_on_its_way_is_told_in_words_and_a_refused_one_is_lost() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Ask docs" }))
        .await;
    let named = json!({ "description": "Write the docs", "name": "docs" });
    rig.told("PostToolUse", launched("toolu_a", named, A)).await;
    let letter = json!({
        "tool_name": "SendMessage", "tool_use_id": "toolu_m",
        "tool_input": { "to": "docs", "summary": "Add a line", "message": "Add a line on add()." },
    });
    let writing = rig.told("PreToolUse", letter.clone()).await;
    assert_eq!(writing.activity.as_deref(), Some("Writing to docs"));
    let row = |rig: &Rig| -> TraceEvent {
        let mut rows = rig.rows().into_iter();
        rows.find(|row| row.kind == TraceKind::Letter).unwrap()
    };
    assert!(row(&rig).is_running());
    assert_eq!(row(&rig).summary, "Add a line");

    rig.told("PermissionDenied", letter).await;
    let refused = row(&rig);
    assert!(!refused.is_running());
    let TracePayload::Letter { text, delivery, .. } = refused.payload else {
        panic!("not a letter");
    };
    assert_eq!(text, "Add a line on add().");
    assert_eq!(delivery, Delivery::lost("Not allowed"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_teammate_that_goes_idle_sleeps_and_holds_nobody() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Ask docs" }))
        .await;
    let named = json!({ "description": "Write the docs", "name": "docs" });
    rig.told("PostToolUse", launched("toolu_a", named, A)).await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    let (_, waiting) = rig.stops("It is on it.", &[subagent(A)]).await;
    assert_eq!(waiting.agent_status, AgentStatus::Working);
    rig.told("TeammateIdle", json!({ "teammate_name": "docs" }))
        .await;
    let seen = picture(&rig);
    assert_eq!(member(&seen, A).standing(), Standing::Done);
    assert_eq!(member(&seen, A).report(), None, "it said nothing");
    let (_, rested) = rig.stops("Done.", &[]).await;
    assert_eq!(rested.agent_status, AgentStatus::Idle);
}

fn note(agent: &str, call: &str, tokens: u64) -> String {
    format!(
        "<task-notification>\n<task-id>{agent}</task-id>\n<tool-use-id>{call}</tool-use-id>\n\
         <status>completed</status>\n<summary>Agent \"Port it\" finished</summary>\n\
         <result>Ported.</result>\n<usage><subagent_tokens>{tokens}</subagent_tokens>\
         <tool_uses>4</tool_uses><duration_ms>12574</duration_ms></usage>\n</task-notification>"
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_that_waits_in_the_queue_tells_the_cost_and_nothing_twice() {
    let folder = tempfile::tempdir().unwrap();
    let transcript = folder.path().join("talk.jsonl");
    std::fs::write(&transcript, "").unwrap();
    let within = |mut body: Value| {
        body["transcript_path"] = json!(transcript);
        body
    };
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", within(json!({ "prompt": "Port it" })))
        .await;
    let task = json!({ "description": "Port it", "run_in_background": true });
    rig.told("PreToolUse", within(launch("toolu_a", task.clone())))
        .await;
    rig.told("PostToolUse", within(launched("toolu_a", task, A)))
        .await;
    rig.told("SubagentStart", within(by(A, json!({})))).await;
    rig.told("SubagentStop", within(by(A, stopped("Ported."))))
        .await;
    assert_eq!(member(&picture(&rig), A).toll(), None);

    let queued = json!({
        "type": "queue-operation",
        "operation": "enqueue",
        "content": note(A, "toolu_a", 67_385),
    });
    std::fs::write(&transcript, format!("{queued}\n")).unwrap();
    rig.told("PreToolUse", within(bash("toolu_x", "ls"))).await;
    let seen = picture(&rig);
    assert_eq!(member(&seen, A).toll().unwrap().tokens, 67_385);
    assert_eq!(member(&seen, A).standing(), Standing::Done);
    let once = expected(&[
        (WordKind::Task, "main", "A"),
        (WordKind::Report, "A", "main"),
    ]);
    assert_eq!(told(&seen), once);

    rig.told(
        "UserPromptSubmit",
        within(json!({ "prompt": note(A, "toolu_a", 67_385) })),
    )
    .await;
    assert_eq!(told(&picture(&rig)), once, "the same note, once more");
}
