#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_core::{Store, TaskSession, Unsent};

#[test]
fn unsent_words_are_kept_until_they_are_gone_or_the_session_is() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let session = TaskSession::new("Totals", "prompt", "/work");
    let mut unsent = Unsent {
        text: "половина мысли".to_owned(),
        is_goal: false,
        queued: vec!["then add tests".to_owned(), "then push".to_owned()],
    };
    {
        let store = Store::open(&path).unwrap();
        store.upsert_session(&session).unwrap();
        store.keep_unsent(session.id, &unsent).unwrap();
        unsent.queued.pop();
        store.keep_unsent(session.id, &unsent).unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(store.unsent().unwrap()[&session.id], unsent);

    store.keep_unsent(session.id, &Unsent::default()).unwrap();
    assert!(store.unsent().unwrap().is_empty());

    store.keep_unsent(session.id, &unsent).unwrap();
    store.delete_session(session.id).unwrap();
    store.keep_unsent(session.id, &unsent).unwrap();
    assert!(
        store.unsent().unwrap().is_empty(),
        "a late write brings nothing back"
    );
}
