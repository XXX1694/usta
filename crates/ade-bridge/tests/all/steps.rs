use ade_core::{AgentStatus, Doing, Fact, TaskSession, Toil, TracePayload, time};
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
    let step = doing(&session);
    assert!(step.is_open() && step.since.is_some());

    let over = rig.told("PostToolUse", done(call)).await;
    let step = doing(&over);
    assert!(!step.is_open());
    let later = over.doing_at(step.turns_at().unwrap()).unwrap();
    assert!(later.act.is(&Told::Thinking));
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
    assert!(step.is_open());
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
    assert_eq!(asked.as_ref().unwrap().wish.as_ref(), Some(&wish));
    request.abort();

    let edit = json!({
        "tool_name": "Edit",
        "tool_input": { "file_path": "/w/lib/split.dart", "old_string": "a", "new_string": "b" },
    });
    let (request, _) = rig.asks(edit).await;
    let attention = rig.latest_session().attention;
    assert_eq!(attention.as_deref(), Some("Wants to edit split.dart"));
    request.abort();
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
