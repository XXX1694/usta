use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, Store, Worn};
use gpui_kit::TestAppContext;

use crate::support::{cockpit, feed, open, project, session, wait_until};

#[gpui_kit::test]
fn a_sign_that_was_handed_out_is_the_same_after_a_restart(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::clone(&store), cx));
    let harbor = project("harbor_app");
    let begun = ["Biometric unlock", "Invoice table", "Uneven splits"]
        .map(|title| session(&harbor, title, AgentStatus::Working));
    let told = begun.iter().cloned().map(Arc::new).map(BusEvent::Session);
    let events = [BusEvent::Project(Arc::new(harbor))]
        .into_iter()
        .chain(told);
    feed(&shell, cx, events.collect());
    let worn =
        |id: SessionId| cockpit.read_with(cx, |cockpit, _| cockpit.state().session(id)?.sign);
    let given = begun.each_ref().map(|session| worn(session.id));
    let handed_out = [0, 1, 2].map(|at| Some(Worn { ink: at, dots: at }));
    assert_eq!(given, handed_out, "the window gave each its own");
    let kept = |store: &Store| {
        let read = |id: SessionId| store.session(id).ok().flatten()?.sign;
        begun.each_ref().map(|session| read(session.id))
    };
    wait_until(cx, "the signs to reach the store", |_| {
        kept(&store) == given
    });

    let again = Store::open(&file).unwrap();
    assert_eq!(
        kept(&again),
        given,
        "the file holds them for the next start"
    );
    let restored = again.recent_sessions(begun.len()).unwrap();
    assert_eq!(restored.len(), begun.len());
    for session in restored.into_iter().map(Worn::as_it_was_kept) {
        let at = begun
            .iter()
            .position(|known| known.id == session.id)
            .unwrap();
        assert_eq!(
            session.sign, given[at],
            "the next window is told the same sign"
        );
    }
}
