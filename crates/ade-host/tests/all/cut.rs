use std::fs;

use ade_core::{
    QueueDo, QueueReason, QueueRun, QueueSend, QueueStep, QueueTaskId, QueuedTask, RunWhy,
    SendState, SendWhy, SessionId, Store, TaskPlace, TaskSession, time,
};
use serde_json::json;

use crate::yard::Yard;

struct Cut {
    step: QueueStep,
    reason: Option<QueueReason>,
    sent: SendState,
    is_in_the_talk: bool,
}

async fn cut_there(cut: Cut) -> (Yard, QueueTaskId, String) {
    let mut yard = Yard::opens().await;
    yard.asks(QueueDo::Pause).await;
    let mut draft = yard.draft("round the total");
    draft.place = TaskPlace::Main;
    let id = yard.adds(draft).await;
    let shop = yard.shop.clone();
    drop(yard.window);
    let folder = yard.house.stops().await;
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let session = SessionId::new();
    let conversation = format!("c0de-{session}");
    let talk = folder.path().join("talk.jsonl");
    let mut known = TaskSession::new("Round", "", &shop.root)
        .with_id(session)
        .with_project(shop.id);
    known.agent_session = Some(conversation.clone());
    known.transcript = Some(talk.clone());
    store.upsert_session(&known).unwrap();
    let at = time::now();
    let mut task: QueuedTask = store.queue().unwrap().remove(0);
    let mut send: QueueSend = task.send(SendWhy::Task, 1, at).unwrap();
    (task.step, task.reason, task.session_id) = (cut.step, cut.reason, Some(session));
    send.state = cut.sent;
    send.typed_at = (cut.sent != SendState::Planned).then_some(at);
    send.heard_at = cut.sent.is_settled().then_some(at);
    let run = QueueRun::begins(id, 1, session, RunWhy::First, at);
    store.keep_queued(&[task], Some(&run), Some(&send)).unwrap();
    if cut.is_in_the_talk {
        let line = json!({
            "type": "user",
            "timestamp": time::now().to_rfc3339(),
            "message": { "role": "user", "content": "round the total" },
        });
        fs::write(talk, format!("{line}\n")).unwrap();
    }
    drop(store);
    let mut yard = Yard::over(folder, shop).await;
    yard.asks(QueueDo::Resume).await;
    (yard, id, conversation)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_that_was_asked_about_before_its_first_word_is_still_told() {
    let (mut yard, id, _) = cut_there(Cut {
        step: QueueStep::Asked,
        reason: Some(QueueReason::SignIn),
        sent: SendState::Planned,
        is_in_the_talk: false,
    })
    .await;
    yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("heard"), "round the total\n");
    let started = yard.read("started");
    assert!(!started.contains("--resume"), "nothing was said: {started}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_that_was_heard_before_the_host_wrote_it_down_is_not_told_again() {
    for (step, sent) in [
        (QueueStep::Starting, SendState::Heard),
        (QueueStep::Starting, SendState::Typed),
        (QueueStep::Asked, SendState::Heard),
        (QueueStep::Asked, SendState::Typed),
    ] {
        let (mut yard, id, conversation) = cut_there(Cut {
            step,
            reason: (step == QueueStep::Asked).then_some(QueueReason::Permission),
            sent,
            is_in_the_talk: true,
        })
        .await;
        let done = yard.is_in(id, QueueStep::Done).await;
        assert_eq!(yard.read("heard"), "continue\n", "{step:?} {sent:?}");
        let started = yard.read("started");
        assert!(started.contains(&conversation), "{started}");
        assert!(done.started_at.is_some());
    }
}
