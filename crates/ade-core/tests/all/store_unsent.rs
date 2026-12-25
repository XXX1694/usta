use ade_core::{Changing, EventId, Store, TaskSession, Unsent, time};

#[test]
fn unsent_words_are_kept_until_they_are_gone_or_the_session_is() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let session = TaskSession::new("Totals", "prompt", "/work");
    let mut unsent = Unsent {
        text: "половина мысли".to_owned(),
        is_goal: false,
        queued: vec!["then add tests".to_owned(), "then push".to_owned()],
        changing: Some(Changing {
            message: EventId::new(),
            said_at: time::now(),
            before: "another thought".to_owned(),
            was_a_goal: false,
        }),
        ..Unsent::default()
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

#[test]
fn a_message_on_its_way_is_not_offered_again_and_not_lost() {
    let store = Store::open_in_memory().unwrap();
    let session = TaskSession::new("Totals", "prompt", "/work");
    store.upsert_session(&session).unwrap();
    let words = |queued: &[&str]| Unsent {
        queued: queued.iter().map(|text| (*text).to_owned()).collect(),
        ..Unsent::default()
    };
    let kept = || store.unsent().unwrap().remove(&session.id);
    assert_eq!(
        store.message_sets_off(session.id, time::now()).unwrap(),
        None
    );
    store
        .keep_unsent(session.id, &words(&["one", "two"]))
        .unwrap();
    let going = store.message_sets_off(session.id, time::now()).unwrap();
    let going = going.unwrap();
    assert_eq!(going.text, "one");
    assert_eq!(kept().unwrap().queued, ["two"]);
    let second = store.message_sets_off(session.id, time::now()).unwrap();
    assert_eq!(second, None, "one at a time");

    store
        .keep_unsent(session.id, &words(&["two", "three"]))
        .unwrap();
    assert_eq!(
        kept().unwrap().going,
        Some(going),
        "a window cannot drop it"
    );
    store.message_turns_back(session.id).unwrap();
    assert_eq!(kept().unwrap(), words(&["one", "two", "three"]));

    store.message_sets_off(session.id, time::now()).unwrap();
    store.messages_turn_back().unwrap();
    assert_eq!(kept().unwrap(), words(&["one", "two", "three"]));

    store.message_sets_off(session.id, time::now()).unwrap();
    store.message_arrived(session.id).unwrap();
    assert_eq!(kept().unwrap(), words(&["two", "three"]));

    store.message_sets_off(session.id, time::now()).unwrap();
    store.messages_wait_for_the_person(session.id).unwrap();
    let held = Unsent {
        is_held: true,
        ..words(&["three"])
    };
    assert_eq!(kept().unwrap(), held);
    let next = store.message_sets_off(session.id, time::now()).unwrap();
    assert_eq!(next, None, "the rest waits for the person");
}

#[test]
fn words_kept_by_an_earlier_usta_are_read() {
    let kept = r#"{"text":"half a thought","is_goal":false,"queued":[]}"#;
    let unsent: Unsent = serde_json::from_str(kept).unwrap();
    assert_eq!(unsent.text, "half a thought");
    assert_eq!(unsent.changing, None);
}
