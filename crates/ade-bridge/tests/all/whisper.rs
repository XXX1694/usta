use ade_core::{BusEvent, Whisper};
use serde_json::{Value, json};

use crate::support::team::{A, stopped};
use crate::support::{Rig, bash, by, rig, stop};

fn answers(rig: &Rig) -> Vec<Whisper> {
    let said = rig.seen.iter().filter_map(|event| match event {
        BusEvent::Whisper(session, said) => {
            assert_eq!(*session, rig.session.id);
            Some(Whisper::clone(said))
        }
        _ => None,
    });
    said.collect()
}

fn of_nobody(said: &str) -> Value {
    json!({
        "agent_id": "a3b238cafe874c7c4",
        "agent_type": "",
        "agent_transcript_path": "/x",
        "last_assistant_message": said,
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_beside_the_talk_is_told_and_changes_nothing_in_it() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Wait a while" }))
        .await;
    rig.told("PreToolUse", bash("toolu_1", "sleep 14")).await;
    rig.quiet().await;
    let (rows, before) = (rig.rows(), rig.latest_session());

    rig.told("SubagentStop", of_nobody("  heron\n")).await;
    rig.quiet().await;
    let said = answers(&rig);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].text, "heron");
    assert_eq!(rig.rows(), rows, "no line of it is in the talk");
    let after = rig.latest_session();
    assert_eq!(after.agent_status, before.agent_status);
    assert_eq!(after.tasks, before.tasks);

    rig.told("Stop", stop("finished", &[])).await;
    assert_eq!(answers(&rig).len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_helper_with_a_name_and_one_without_words_say_nothing_beside() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told("SubagentStop", by(A, stopped("Ported."))).await;
    rig.told("SubagentStop", of_nobody("  ")).await;
    rig.quiet().await;
    assert_eq!(answers(&rig), []);
}
