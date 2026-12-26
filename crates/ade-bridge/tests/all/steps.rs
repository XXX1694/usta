use ade_core::{
    AgentStatus, BusEvent, Doing, Fact, PermissionDecision, TaskSession, Toil, TracePayload,
    UserReply, time,
};
use ade_words::Told;
use serde_json::{Value, json};

use crate::support::{Rig, bash, by, rig};

fn doing(session: &TaskSession) -> Doing {
    session.doing().unwrap()
}

fn done(mut call: Value) -> Value {
    call["tool_response"] = json!({ "stdout": "ok" });
    call
}

async fn thinks(rig: &mut Rig) -> TaskSession {
    let thinks = |event: &BusEvent| match event {
        BusEvent::Session(session) if doing(session).act.is(&Told::Thinking) => {
            Some(TaskSession::clone(session))
        }
        _ => None,
    };
    rig.until("the agent to think", thinks).await
}

async fn begun() -> Rig {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Fix the build" }))
        .await;
    rig
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_is_told_by_what_it_does_and_its_own_words_stay_a_note() {
    let mut rig = begun().await;
    let mut call = bash("toolu_1", "cargo test -p atlas");
    call["tool_input"]["description"] = json!("Make sure nothing broke");
    let session = rig.told("PreToolUse", call.clone()).await;
    assert_eq!(session.activity.as_deref(), Some("Running tests"));
    assert_eq!(session.toil(), Toil::Checks);
    assert_eq!(
        session.activity_note.as_deref(),
        Some("Make sure nothing broke")
    );
    assert!(doing(&session).since.is_some());

    let over = rig.told("PostToolUse", done(call)).await;
    assert_eq!(doing(&over), doing(&session), "one can read what it was");
    let later = thinks(&mut rig).await;
    assert!(doing(&later).since > doing(&session).since);
    assert_eq!(later.activity_note, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_long_step_is_told_again_when_a_short_one_beside_it_is_over() {
    let mut rig = begun().await;
    let long = rig
        .told("PreToolUse", bash("toolu_1", "npm run build"))
        .await;
    let since = doing(&long).since.unwrap();
    rig.told("PreToolUse", bash("toolu_2", "git status")).await;
    let after = rig
        .told("PostToolUse", done(bash("toolu_2", "git status")))
        .await;
    let step = doing(&after);
    assert_eq!(step.act.in_english(), "Running the “build” script");
    let began = step.since.unwrap();
    assert!((began - since).num_milliseconds().abs() < 1_000);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_step_of_a_subagent_does_not_end_the_one_of_the_main_agent() {
    let mut rig = begun().await;
    let main = rig.told("PreToolUse", bash("toolu_1", "cargo test")).await;
    let theirs = by("a1", bash("toolu_a", "ls"));
    rig.told("PreToolUse", theirs.clone()).await;
    let after = rig.told("PostToolUse", done(theirs)).await;
    assert_eq!(doing(&after), doing(&main));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_carries_what_will_happen() {
    let mut rig = begun().await;
    let push = json!({ "tool_name": "Bash", "tool_input": { "command": "git push -f" } });
    let (request, card) = rig.asks(push).await;
    let session = rig.latest_session();
    let Some(Fact::Wants(wish)) = session.asking() else {
        panic!("{:?}", session.attention);
    };
    assert_eq!(wish.wants(), "Wants to overwrite a branch on the server");
    let TracePayload::Permission { asked, .. } = &card.payload else {
        panic!("{card:?}");
    };
    assert_eq!(asked.as_ref().unwrap().wish.as_deref(), Some(&wish));
    request.abort();

    let folder = rig.session.project_root.display().to_string();
    for (file, told) in [
        (
            format!("{folder}/lib/split.dart"),
            "Wants to edit split.dart",
        ),
        (
            "/w/lib/split.dart".to_owned(),
            "Wants to edit split.dart outside this project",
        ),
    ] {
        let edit = json!({
            "tool_name": "Edit",
            "tool_input": { "file_path": file, "old_string": "a", "new_string": "b" },
        });
        let (request, _) = rig.asks(edit).await;
        let attention = rig.latest_session().attention;
        assert_eq!(attention.as_deref(), Some(told));
        request.abort();
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_folder_of_the_session_is_inside_the_project() {
    let mut rig = begun().await;
    let folder = rig.session.project_root.display().to_string();
    let inside = bash("toolu_1", &format!("rm -rf {folder}/build"));
    let session = rig.told("PreToolUse", inside).await;
    assert_eq!(session.activity.as_deref(), Some("Deleting a folder"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turn_that_ends_is_a_rest_and_only_then_news() {
    let mut rig = begun().await;
    let before = time::now();
    let working = rig.told("PreToolUse", bash("toolu_1", "ls")).await;
    assert_eq!(working.rested_at, None);
    let (_, rested) = rig.stops("All done.", &[]).await;
    assert_ne!(rested.agent_status, AgentStatus::Working);
    assert!(rested.rested_at.unwrap() >= before);
    assert!(rested.has_news());
    let again = rig
        .told("UserPromptSubmit", json!({ "prompt": "More" }))
        .await;
    assert!(!again.has_news());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_step_that_was_not_allowed_is_over() {
    let mut rig = begun().await;
    let call = bash("toolu_1", "rm -rf build");
    rig.told("PreToolUse", call.clone()).await;
    rig.told("PermissionDenied", call).await;
    thinks(&mut rig).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_allowed_is_what_goes_on() {
    let mut rig = begun().await;
    let call = bash("toolu_1", "npm install left-pad");
    rig.told("PreToolUse", call.clone()).await;
    let (request, card) = rig.asks(call).await;
    let TracePayload::Permission { request_id, .. } = &card.payload else {
        panic!("{card:?}");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id: request_id.clone(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    });
    request.await.unwrap();
    rig.quiet().await;
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::Working);
    assert_eq!(session.activity.as_deref(), Some("Installing a package"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_is_read_from_where_the_agent_stands() {
    let mut rig = begun().await;
    let root = rig.session.project_root.clone();
    let elsewhere = root.with_file_name("elsewhere");
    let outside = "Deleting files outside the project";
    for (at, command, told) in [
        (root.join("app"), "rm -rf ../build", "Deleting a folder"),
        (elsewhere, "rm -rf build", outside),
    ] {
        let mut call = bash("toolu_1", command);
        call["cwd"] = json!(at);
        let session = rig.told("PreToolUse", call).await;
        assert_eq!(session.activity.as_deref(), Some(told), "{at:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_step_soon_after_the_last_one_leaves_no_word_between_them() {
    let mut rig = begun().await;
    for id in ["toolu_1", "toolu_2", "toolu_3"] {
        let call = bash(id, "cargo test");
        rig.told("PreToolUse", call.clone()).await;
        rig.told("PostToolUse", done(call)).await;
    }
    let thinking = rig.seen.iter().filter(|event| match event {
        BusEvent::Session(session) => session.activity.as_deref() == Some("Thinking"),
        _ => false,
    });
    assert_eq!(thinking.count(), 1, "only before the first step");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_behind_a_link_is_not_outside_of_itself() {
    let mut rig = begun().await;
    let real = tempfile::tempdir().unwrap();
    let link = rig.home.path().join("linked");
    std::os::unix::fs::symlink(real.path(), &link).unwrap();
    let mut session = rig.latest_session();
    session.project_root = link;
    session.touch();
    rig.bus.publish_session(session);
    rig.quiet().await;
    let mut call = bash("toolu_1", "rm -rf build");
    call["cwd"] = json!(real.path().canonicalize().unwrap());
    let session = rig.told("PreToolUse", call).await;
    assert_eq!(session.activity.as_deref(), Some("Deleting a folder"));
}

#[tokio::test(flavor = "multi_thread")]
async fn every_tool_has_a_state_of_the_agent() {
    let mut rig = begun().await;
    for (tool, input, toil) in [
        ("Read", json!({ "file_path": "/w/a.rs" }), Toil::Reads),
        ("Grep", json!({ "pattern": "fn" }), Toil::Reads),
        ("Glob", json!({ "pattern": "*.rs" }), Toil::Reads),
        ("WebFetch", json!({ "url": "https://a.b" }), Toil::Reads),
        ("WebSearch", json!({ "query": "a" }), Toil::Reads),
        ("Edit", json!({ "file_path": "/w/a.rs" }), Toil::Writes),
        ("Write", json!({ "file_path": "/w/a.rs" }), Toil::Writes),
        (
            "NotebookEdit",
            json!({ "notebook_path": "/w/a.ipynb" }),
            Toil::Writes,
        ),
        ("TodoWrite", json!({ "todos": [] }), Toil::Writes),
        ("Bash", json!({ "command": "cargo test" }), Toil::Checks),
        ("Bash", json!({ "command": "cargo build" }), Toil::Thinks),
    ] {
        let called = json!({
            "tool_name": tool,
            "tool_use_id": format!("toolu_{tool}_{toil:?}"),
            "tool_input": input,
        });
        let session = rig.told("PreToolUse", called.clone()).await;
        assert_eq!(session.toil(), toil, "{tool}");
        rig.told("PostToolUse", done(called)).await;
    }
}
