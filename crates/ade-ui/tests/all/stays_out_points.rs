use std::sync::Arc;

use ade_core::{BusEvent, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_git::Checkpoints;
use ade_ui::cockpit::NoPoint;
use ade_ui::ids;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::stays_out::{is_installed, leaves_all, taken_out};
use crate::support::repo::{commit_all, git, write};
use crate::support::services::is_there as sees;
use crate::support::settings::click;
use crate::support::stand::{Stand, later, stand};
use crate::support::{feed, frame, trace, wait_until};

const WHY: &str = "Usta was taken out of this project, so the files before this message are not \
                   kept. Connect Usta again, and they are kept from the next message on.";

fn message(session: &TaskSession, text: &str) -> TraceEvent {
    let said = TracePayload::Text {
        text: text.to_owned(),
    };
    trace(session, TraceKind::Prompt, text)
        .with_payload(said)
        .finished()
}

fn point_before(
    stand: &Stand,
    message: &TraceEvent,
    cx: &mut VisualTestContext,
) -> Result<String, NoPoint> {
    stand.cockpit.read_with(cx, |cockpit, _| {
        let point = cockpit.point_before(message);
        point.map(|point| point.note.clone())
    })
}

fn why_not(stand: &Stand, message: &TraceEvent, cx: &mut VisualTestContext) -> Option<String> {
    stand.cockpit.read_with(cx, |cockpit, _| {
        let why = cockpit.why_no_point_before(message);
        why.map(str::to_owned)
    })
}

fn shown(stand: &Stand, session: &TaskSession, cx: &mut VisualTestContext) {
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(session.id, cx));
    frame(cx);
}

#[gpui_kit::test]
fn after_a_leave_no_message_there_offers_to_go_back_and_its_hour_says_why(cx: &mut TestAppContext) {
    ade_git::isolate();
    cx.executor().allow_parking();
    let (stand, shell, cx) = stand(cx);
    let root = stand.folder("shop");
    git(&root, &["init", "--quiet"]);
    write(&root, "cart.rs", "one\n");
    commit_all(&root, "shop");
    let own = root.join(".git/usta");
    let shop = stand.add(&root, cx);
    is_installed(&stand, shop, cx);
    let session = TaskSession::new("Add coupons", "", &root).with_project(shop);
    let kept = Checkpoints::of(&root, &session.id.to_string()).unwrap();
    let taken_by_the_leave = kept.take("Add coupons").unwrap().id;
    let earlier = message(&session, "Add coupons");
    let told = vec![
        BusEvent::Session(Arc::new(session.clone())),
        BusEvent::Trace(Arc::new(earlier.clone())),
    ];
    feed(&shell, cx, told);
    shown(&stand, &session, cx);
    wait_until(cx, "the points to be read", |cx| {
        point_before(&stand, &earlier, cx).is_ok()
    });
    assert!(sees(ids::back_sign(earlier.id), cx), "it is offered");
    assert_eq!(why_not(&stand, &earlier, cx), None);

    leaves_all(&stand, 1, cx);
    assert!(!own.exists(), "the leave took the points");
    let after = message(&session, "Try it another way");
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(after.clone()))]);
    shown(&stand, &session, cx);
    later(cx);

    for written in [&earlier, &after] {
        assert_eq!(
            point_before(&stand, written, cx),
            Err(NoPoint::TakenOut),
            "{}",
            written.summary
        );
        assert_eq!(why_not(&stand, written, cx).as_deref(), Some(WHY));
        assert!(!sees(ids::back_sign(written.id), cx), "nothing to press");
        assert!(sees(ids::back_hour(written.id), cx), "the hour says why");
    }
    assert!(!own.exists(), "and no look of the window brought it back");
    assert!(kept.list().unwrap().is_empty());

    stand.show(shop, cx);
    click(ids::PROJECT_INSTALL_HOOKS, cx);
    is_installed(&stand, shop, cx);
    wait_until(cx, "the leave to be over", |cx| taken_out(&stand, cx) == 0);
    let kept_again = kept.take("Now with the hooks").unwrap();
    let again = message(&session, "Now with the hooks");
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(again.clone()))]);
    shown(&stand, &session, cx);
    wait_until(cx, "the new point to be read", |cx| {
        point_before(&stand, &again, cx).is_ok()
    });

    assert_eq!(point_before(&stand, &again, cx), Ok(kept_again.note));
    let came_back = stand.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.point_kept(session.id, &taken_by_the_leave);
        known.is_some()
    });
    assert!(!came_back, "what the leave took is not offered again");
}
