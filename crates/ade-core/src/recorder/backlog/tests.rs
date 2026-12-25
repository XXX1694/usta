use std::sync::Arc;

use super::*;
use crate::ids::ProjectId;
use crate::project::Project;
use crate::session::{Stage, TaskSession};
use crate::store::Store;
use crate::trace::TracePayload;

const MEBIBYTE: usize = 1024 * 1024;

fn line(session: SessionId, text: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Message, "").with_payload(
        TracePayload::Text {
            text: text.to_owned(),
        },
    )
}

fn told(event: &BusEvent) -> &str {
    match event {
        BusEvent::Trace(row) => match &row.payload {
            TracePayload::Text { text } => text,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn push(backlog: &mut Backlog, row: &TraceEvent) {
    backlog.push(BusEvent::Trace(Arc::new(row.clone())));
}

fn failure() -> Outcome {
    Ok(Err(StoreError::Poisoned))
}

#[test]
fn what_waits_stays_bounded_keeps_the_newest_and_the_loss_is_told_in_words() {
    let mut backlog = Backlog::default();
    let session = SessionId::new();
    for number in 0..300 {
        push(
            &mut backlog,
            &line(session, &number.to_string().repeat(MEBIBYTE / 3)),
        );
        assert!(backlog.bytes <= MAX_BYTES, "{number}: {}", backlog.bytes);
    }
    assert!(backlog.len() > 200);
    let last = backlog.waiting.back().unwrap();
    assert!(told(&last.event).starts_with("299"));

    let news = backlog.news_of_losses();
    let [row] = news.as_slice() else {
        panic!("one row for one chat: {news:?}");
    };
    let lost = 300 - backlog.len();
    assert!(lost > 0);
    assert_eq!(
        told(&BusEvent::Trace(Arc::new(row.clone()))),
        format!(
            "Usta could not save {lost} lines of this chat. They will be missing after a restart."
        )
    );
    assert!(backlog.news_of_losses().is_empty(), "told once");
}

#[test]
fn a_message_that_grows_waits_as_one_line_in_its_first_place() {
    let mut backlog = Backlog::default();
    let session = SessionId::new();
    let (growing, other) = (line(session, "a"), line(session, "other"));
    push(&mut backlog, &growing);
    push(&mut backlog, &other);
    for length in 2..1_000 {
        let text = "a".repeat(length);
        let grown = growing.clone().with_payload(TracePayload::Text { text });
        push(&mut backlog, &grown);
    }
    assert_eq!(backlog.len(), 2);
    let batch = backlog.next_batch();
    assert_eq!((told(&batch[0]).len(), told(&batch[1])), (999, "other"));
    assert!(backlog.learn(Ok(Ok(()))));
    assert_eq!((backlog.bytes, backlog.latest.len()), (0, 0));
}

#[test]
fn a_line_that_changes_while_its_last_state_is_written_is_written_again() {
    let mut backlog = Backlog::default();
    let row = line(SessionId::new(), "first");
    push(&mut backlog, &row);
    assert_eq!(told(&backlog.next_batch()[0]), "first");
    let text = "second".to_owned();
    push(
        &mut backlog,
        &row.clone().with_payload(TracePayload::Text { text }),
    );
    assert!(!backlog.learn(failure()), "and the first write fails");

    let batch = backlog.next_batch();
    let batch: Vec<&str> = batch.iter().map(told).collect();
    assert_eq!(batch, ["first", "second"], "the last word stays the last");
}

#[test]
fn a_session_that_was_deleted_is_not_overtaken_by_its_own_later_state() {
    let mut backlog = Backlog::default();
    let session = TaskSession::new("s", "", "/work");
    let told = || BusEvent::Session(Arc::new(session.clone()));
    backlog.push(told());
    backlog.push(BusEvent::SessionDeleted(session.id));
    backlog.push(told());
    let batch = backlog.next_batch();
    assert!(matches!(
        batch.as_slice(),
        [
            BusEvent::Session(_),
            BusEvent::SessionDeleted(_),
            BusEvent::Session(_)
        ]
    ));
}

#[test]
fn a_line_that_was_lost_and_came_again_is_not_missed() {
    let mut losses = Losses::default();
    let row = BusEvent::Trace(Arc::new(line(SessionId::new(), "x")));
    losses.add(&row);
    losses.comes_again(&row);
    assert!(losses.news().is_empty());
}

#[test]
fn a_loss_that_was_told_is_taken_back_once_everything_came_again() {
    let mut losses = Losses::default();
    let session = TaskSession::new("s", "", "/work");
    let row = BusEvent::Trace(Arc::new(line(session.id, "x")));
    let itself = BusEvent::Session(Arc::new(session));
    losses.add(&row);
    losses.add(&itself);
    let news = losses.news();
    let [lost] = news.as_slice() else {
        panic!("one row for one chat: {news:?}");
    };
    let said = BusEvent::Trace(Arc::new(lost.clone()));
    assert!(told(&said).starts_with("Usta could not save this session itself."));
    losses.comes_again(&itself);
    losses.comes_again(&row);
    let news = losses.news();
    assert_eq!((news.len(), news[0].id), (1, lost.id), "the same row");
    assert_eq!(news[0].summary, "This chat is saved again");
}

fn state(session: &TaskSession, title: &str) -> BusEvent {
    let mut session = session.clone();
    session.title = title.to_owned();
    BusEvent::Session(Arc::new(session))
}

fn overflow(backlog: &mut Backlog, session: SessionId) {
    for number in 0..300 {
        let text = number.to_string().repeat(MEBIBYTE / 3);
        push(backlog, &line(session, &text));
    }
}

fn titles(batch: &[BusEvent]) -> Vec<&str> {
    batch
        .iter()
        .filter_map(|event| match event {
            BusEvent::Session(session) => Some(session.title.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn only_lines_are_lost_a_project_and_a_session_never() {
    let mut backlog = Backlog::default();
    let project = Project::new("harbor", "/work");
    let session = TaskSession::new("s", "", "/work");
    backlog.push(BusEvent::Project(Arc::new(project)));
    backlog.push(state(&session, "first"));
    overflow(&mut backlog, session.id);
    backlog.push(state(&session, "second"));
    overflow(&mut backlog, session.id);
    assert!(backlog.bytes <= MAX_BYTES);
    assert!(!backlog.is_stored_up_to(backlog.front));
    let batch = backlog.next_batch();
    assert!(matches!(batch[0], BusEvent::Project(_)));
    assert_eq!(titles(&batch), ["second"], "its last state, once");
    while !backlog.is_empty() {
        assert!(backlog.learn(Ok(Ok(()))));
        backlog.next_batch();
    }
    assert_eq!((backlog.bytes, backlog.latest.len()), (0, 0));
}

#[test]
fn what_is_not_saved_is_counted_in_lines_of_the_chats() {
    let mut backlog = Backlog::default();
    let count = backlog.count();
    let lines = || count.load(Ordering::Relaxed);
    let session = TaskSession::new("s", "", "/work");
    let row = line(session.id, "a");
    backlog.push(state(&session, "s"));
    push(&mut backlog, &row);
    push(&mut backlog, &row);
    push(&mut backlog, &line(session.id, "b"));
    assert_eq!((lines(), backlog.len()), (2, 3));
    backlog.next_batch();
    assert!(!backlog.learn(failure()));
    push(&mut backlog, &line(session.id, "c"));
    assert_eq!(lines(), 3, "what is being written waits as well");
    backlog.next_batch();
    assert!(backlog.learn(Ok(Ok(()))));
    assert_eq!((lines(), backlog.len()), (0, 0));
}

#[test]
fn an_older_state_that_could_not_be_written_never_follows_a_newer_one() {
    let mut backlog = Backlog::default();
    let session = TaskSession::new("s", "", "/work");
    backlog.push(state(&session, "first"));
    push(&mut backlog, &line(session.id, "beside it"));
    assert_eq!(backlog.next_batch().len(), 2);
    backlog.push(state(&session, "second"));
    overflow(&mut backlog, session.id);
    assert!(!backlog.learn(failure()));
    assert_eq!(titles(&backlog.next_batch()), ["first", "second"]);
}

#[tokio::test]
async fn nothing_is_left_to_retry_after_the_last_event_was_given_up() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&path).unwrap());
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER refused BEFORE INSERT ON sessions
             BEGIN SELECT RAISE(ABORT, 'no'); END;",
        )
        .unwrap();
    let mut backlog = Backlog::default();
    backlog.push(BusEvent::Session(Arc::new(TaskSession::new(
        "s", "", "/work",
    ))));
    for _ in 1..MAX_REFUSALS {
        let batch = backlog.next_batch();
        assert!(!backlog.learn(Ok(store.record(&batch))));
        assert!(backlog.due_at().is_some());
    }
    let batch = backlog.next_batch();
    assert!(backlog.learn(Ok(store.record(&batch))));
    assert!(backlog.is_empty());
    assert_eq!(backlog.due_at(), None);
    let news = backlog.news_of_losses();
    let said = BusEvent::Trace(Arc::new(news[0].clone()));
    assert!(told(&said).starts_with("Usta could not save this session itself."));
}

#[test]
fn an_event_without_a_row_of_its_own_keeps_its_place() {
    let mut backlog = Backlog::default();
    let ids: Vec<ProjectId> = (0..10).map(|_| ProjectId::new()).collect();
    for id in &ids {
        backlog.push(BusEvent::ProjectRemoved(*id));
    }
    let batch = backlog.next_batch();
    let same = batch
        .iter()
        .zip(&ids)
        .all(|(event, id)| matches!(event, BusEvent::ProjectRemoved(gone) if gone == id));
    assert!(same && batch.len() == 10);
}
