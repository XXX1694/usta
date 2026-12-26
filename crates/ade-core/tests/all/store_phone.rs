use ade_core::{PhoneLink, Store, TaskSession, time};

#[test]
fn a_store_keeps_the_wish_for_the_phone_and_never_the_link() {
    let store = Store::open_in_memory().unwrap();
    for wanted in [None, Some(true), Some(false)] {
        let mut session =
            TaskSession::new("Totals", "Add them up", "/work/shop").wanting_the_phone(wanted);
        let seen_at = wanted.map(|_| time::now());
        session.phone.seen_at = seen_at;
        session.phone.link = PhoneLink::On {
            id: Some("cse_1".to_owned()),
            url: Some("https://claude.ai/code/session_1".to_owned()),
            heard_at: time::now(),
        };
        store.upsert_session(&session).unwrap();
        let kept = store.session(session.id).unwrap().unwrap();
        assert_eq!(kept.phone.wanted, wanted);
        assert_eq!(kept.phone.seen_at, seen_at);
        assert_eq!(kept.phone.link, PhoneLink::Off);
    }
}
