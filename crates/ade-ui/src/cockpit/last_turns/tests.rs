use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, BusRecv, Project, SessionId, TaskSession, time};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::cockpit::Cockpit;
use crate::cockpit::sharing::tests::cockpit;
use crate::signal::{Files, Turn};

fn told(files: Files) -> Turn {
    Turn {
        files,
        asked_at: Some(time::now()),
        ..Turn::default()
    }
}

fn at_rest(cx: &mut TestAppContext) -> (Entity<Cockpit>, SessionId, &mut VisualTestContext) {
    let (cockpit, cx) = cockpit(cx);
    let project = Project::new("harbor", "/work/harbor");
    let session = TaskSession::new("Add raf", "Do it", "/work/harbor")
        .with_project(project.id)
        .with_agent_status(AgentStatus::Idle);
    let id = session.id;
    let known = [
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(session)),
    ];
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(known.into_iter().map(BusRecv::Event).collect(), cx);
    });
    (cockpit, id, cx)
}

fn files_told(
    cockpit: &Entity<Cockpit>,
    of: SessionId,
    cx: &mut VisualTestContext,
) -> Option<Files> {
    cockpit.read_with(cx, |cockpit, _| {
        cockpit.turns.of(of, None).map(|turn| turn.files)
    })
}

#[gpui_kit::test]
fn a_read_begun_before_the_window_missed_events_tells_nothing(cx: &mut TestAppContext) {
    let (cockpit, id, cx) = at_rest(cx);
    let same_request = told(Files::Untouched);
    let (before, after) = cockpit.update(cx, |cockpit, _| {
        let (before, asked) = cockpit.asks_for_the_last_turns().unwrap();
        assert_eq!(asked, [id]);
        assert_eq!(cockpit.asks_for_the_last_turns(), None, "asked for once");
        cockpit.reads_the_last_turns_anew();
        let (after, asked) = cockpit.asks_for_the_last_turns().unwrap();
        assert_eq!(asked, [id]);
        (before, after)
    });
    assert_ne!(before, after);

    let fresh = Turn {
        files: Files::Edited,
        ..same_request.clone()
    };
    cockpit.update(cx, |cockpit, cx| {
        cockpit.hears_the_last_turns(after, vec![(id, fresh)], cx);
        cockpit.hears_the_last_turns(before, vec![(id, same_request)], cx);
    });
    assert_eq!(
        files_told(&cockpit, id, cx),
        Some(Files::Edited),
        "the read that came late is of an earlier look"
    );
}

#[gpui_kit::test]
fn a_read_of_a_turn_that_went_stale_meanwhile_tells_nothing(cx: &mut TestAppContext) {
    let (cockpit, id, cx) = at_rest(cx);
    cockpit.update(cx, |cockpit, cx| {
        let (read, _) = cockpit.asks_for_the_last_turns().unwrap();
        cockpit.forgets_the_last_turn(id);
        cockpit.hears_the_last_turns(read, vec![(id, told(Files::Untouched))], cx);
    });
    assert_eq!(files_told(&cockpit, id, cx), None);

    cockpit.update(cx, |cockpit, cx| {
        let (read, asked) = cockpit.asks_for_the_last_turns().unwrap();
        assert_eq!(asked, [id], "it is asked for again");
        cockpit.hears_the_last_turns(read, vec![(id, told(Files::Edited))], cx);
    });
    assert_eq!(files_told(&cockpit, id, cx), Some(Files::Edited));
}
