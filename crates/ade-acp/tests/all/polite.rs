use ade_core::{AgentStatus, BusEvent, PermissionDecision, TaskState, TraceKind, TracePayload};

use crate::support::{Rig, over};

fn row(kind: TraceKind, said: &str) -> (TraceKind, String) {
    (kind, said.to_owned())
}

#[tokio::test]
async fn a_whole_turn_leaves_the_rows_a_turn_of_claude_leaves() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("polite");
    talk.says("Fix the rounding");
    let card = rig.card().await;
    let TracePayload::Permission { detail, asked, .. } = &card.payload else {
        panic!("{card:?}");
    };
    assert_eq!(detail, "make test");
    assert!(
        asked.as_ref().unwrap().wish.is_some(),
        "Usta words the wish"
    );
    rig.answers(&card, PermissionDecision::AllowOnce);
    let rests = rig
        .session_that("the end of the turn", |session| {
            session.activity.as_deref() == Some("The total is right now.")
                && session.agent_status == AgentStatus::ReadyForReview
        })
        .await;
    assert_eq!(
        rig.told(),
        [
            row(TraceKind::Prompt, "Fix the rounding"),
            row(TraceKind::Thought, "The total is rounded twice."),
            row(TraceKind::Message, "I look at the cart."),
            row(TraceKind::ToolCall, "Read cart.rs"),
            row(TraceKind::FileEdit, "Edit cart.rs (+1 −1)"),
            row(TraceKind::Command, "make test"),
            row(TraceKind::Permission, "Bash asks to use make test"),
            row(TraceKind::Message, "The total is right now."),
        ]
    );
    let rows = rig.rows();
    assert!(
        rows.iter()
            .all(|row| row.is_settled() && row.agent == "pretend")
    );
    let command = rows.iter().find(|row| row.kind == TraceKind::Command);
    assert!(
        matches!(&command.unwrap().payload, TracePayload::Command { output, exit_code: Some(0), .. }
            if output == "12 passed")
    );
    let states: Vec<TaskState> = rests.tasks.iter().map(|task| task.state).collect();
    assert_eq!(states, [TaskState::Done, TaskState::Done]);
    assert_eq!(rests.tasks[1].title, "Fix the rounding");
    assert_eq!(rests.context.unwrap().percent(), 12);
    assert_eq!(rests.spent.unwrap().dollars, 0.25);
    assert_eq!(rests.agent_session.as_deref(), Some("pretend-1"));
    assert_eq!(rests.diff.files, 1);
}

#[tokio::test]
async fn a_no_reaches_the_agent_as_a_no_and_a_yes_is_never_for_ever() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("polite");
    talk.says("Fix the rounding");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::Deny);
    rig.session_that("the end", |session| {
        session.activity.as_deref() == Some("The total is right now.")
    })
    .await;
    let commands = rig.rows().into_iter();
    let failed = commands.filter_map(|row| match row.payload {
        TracePayload::Command { exit_code, .. } => exit_code,
        _ => None,
    });
    assert_eq!(failed.collect::<Vec<i32>>(), [1]);
    talk.says("Once more");
    let card = rig.card().await;
    rig.answers(&card, PermissionDecision::AllowAlways);
    rig.session_that("the second end", |session| {
        session.activity.as_deref() == Some("The total is right now.")
    })
    .await;
    talk.closes();
    over(&talk).await;
    let notes = std::fs::read_to_string(&rig.notes).unwrap();
    assert!(notes.contains(r#""optionId":"no""#) && notes.contains(r#""optionId":"yes""#));
    assert!(!notes.contains(r#""optionId":"always""#));
}

#[tokio::test]
async fn a_conversation_that_goes_on_is_not_written_twice() {
    let mut rig = Rig::stands().await;
    let talk = rig.goes_on("polite", Some("pretend-7"));
    talk.says("And now?");
    rig.card().await;
    let prompts = rig.rows();
    let first = &prompts[0];
    assert_eq!(
        (first.kind, first.summary.as_str()),
        (TraceKind::Prompt, "And now?")
    );
    let loaded = rig.heard_by_the_agent("session/load");
    assert_eq!(loaded[0]["params"]["sessionId"], "pretend-7");
    talk.closes();
    over(&talk).await;
}

#[tokio::test]
async fn a_message_said_during_a_turn_waits_for_its_end() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("polite");
    talk.says("First");
    let card = rig.card().await;
    talk.says("Second");
    rig.answers(&card, PermissionDecision::AllowOnce);
    let second = rig.card().await;
    assert_ne!(second.id, card.id);
    let prompts = rig.told().into_iter();
    let prompts: Vec<String> = prompts
        .filter(|(kind, _)| *kind == TraceKind::Prompt)
        .map(|(_, said)| said)
        .collect();
    assert_eq!(prompts, ["First", "Second"]);
    assert_eq!(rig.heard_by_the_agent("session/prompt").len(), 2);
    let messages = rig
        .seen
        .iter()
        .filter(|event| matches!(event, BusEvent::Trace(row) if row.kind == TraceKind::Message));
    assert!(messages.count() >= 2);
}
