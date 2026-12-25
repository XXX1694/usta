use ade_core::{AgentStatus, Effort, Store, StoreAsk};
use gpui_kit::TestAppContext;

use crate::support::stored::stand_at_a_host;
use crate::support::{project, session, wait_until};

#[gpui_kit::test]
fn what_the_window_changes_is_written_by_its_host(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    let shop = project("shop");
    let working = session(&shop, "Fix the total", AgentStatus::Done);
    let gone = session(&shop, "Not needed", AgentStatus::Done);
    {
        let store = Store::open(&stand.file()).unwrap();
        store.upsert_project(&shop).unwrap();
        store.upsert_session(&working).unwrap();
        store.upsert_session(&gone).unwrap();
    }
    stand.opens(cx);
    let cockpit = &stand.cockpit;
    wait_until(cx, "the sessions of the store to be shown", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.state().sessions().len() == 2)
    });
    cockpit.update(cx, |cockpit, cx| {
        cockpit.keep_effort(working.id, Effort::Max, cx);
        assert!(cockpit.rename_session(working.id, "The rounding", cx));
        cockpit.delete_session(gone.id, cx);
    });
    let reads = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the host to write everything", |_| {
        let Some(known) = reads.session(working.id).unwrap() else {
            return false;
        };
        known.effort == Some(Effort::Max)
            && known.title == "The rounding"
            && reads.session(gone.id).unwrap().is_none()
    });
    wait_until(cx, "the window to let go of what the host deleted", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.state().session(gone.id).is_none())
    });
    cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().session(working.id).unwrap();
        assert_eq!(known.title, "The rounding");
        assert_eq!(known.effort, Some(Effort::Max));
    });
}

#[gpui_kit::test]
fn what_another_window_writes_is_seen_here(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    stand.opens(cx);
    let shop = project("shop");
    let host = stand.host.clone().unwrap();
    let mut marked = session(&shop, "Fix the total", AgentStatus::Done);
    marked.rename("Named elsewhere");
    let ask = StoreAsk::Marks {
        session: Box::new(marked.clone()),
    };
    stand.runtime.block_on(host.writes(ask)).unwrap();
    wait_until(cx, "the session to come over", |cx| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.state().session(marked.id);
            known.is_some_and(|known| known.title == "Named elsewhere")
        })
    });
}
