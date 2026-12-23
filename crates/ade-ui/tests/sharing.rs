#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use gpui_kit::TestAppContext;

use support::settings::click;
use support::{cockpit, feed, frame, open, open_session, project, session, trace};

const FILE: &str = "/work/shop/src/cart.ts";

fn edit(session: &TaskSession, path: &str) -> TraceEvent {
    trace(session, TraceKind::FileEdit, path)
        .with_payload(TracePayload::FileEdit {
            path: path.to_owned(),
            added: 1,
            removed: 0,
            diff: String::new(),
        })
        .finished()
}

fn told(session: &TaskSession) -> BusEvent {
    BusEvent::Session(Arc::new(session.clone()))
}

#[gpui_kit::test]
fn two_agents_in_one_file_are_told_and_the_note_can_be_put_away(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    let shop = project("shop");
    let cart = session(&shop, "Fix the cart", AgentStatus::Working);
    let totals = session(&shop, "Round the totals", AgentStatus::Working);
    let mut copy = session(&shop, "In a worktree", AgentStatus::Working);
    copy.project_root = "/slots/shop-1".into();
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(shop.clone())),
            told(&cart),
            told(&totals),
            told(&copy),
            BusEvent::Trace(Arc::new(edit(&cart, FILE))),
            BusEvent::Trace(Arc::new(edit(&copy, FILE))),
            BusEvent::Trace(Arc::new(edit(&totals, "/work/shop/src/total.ts"))),
        ],
    );
    let shared = |cx: &mut gpui_kit::VisualTestContext, of: &TaskSession| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .fault_of_sharing(of.id)
                .map(|fault| fault.advice().to_owned())
        })
    };
    assert_eq!(shared(cx, &cart), None, "other files, or another copy");
    let there = cockpit.read_with(cx, |cockpit, _| cockpit.agent_in(shop.id).is_some());
    assert!(there, "New session can say that somebody works here");

    let clash = BusEvent::Trace(Arc::new(edit(&totals, FILE)));
    feed(&shell, cx, vec![clash]);
    let advice = shared(cx, &cart).unwrap();
    assert!(advice.contains("Round the totals"), "{advice}");
    assert!(advice.contains("cart.ts"), "{advice}");

    open_session(&shell, cx, cart.id);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    frame(cx);
    click(ids::CHANGES_NOTE_CLOSE, cx);
    assert_eq!(shared(cx, &cart), None);
    assert!(
        shared(cx, &totals).is_some(),
        "the other chat still says it"
    );

    let mut done = totals.clone();
    done.agent_status = AgentStatus::Done;
    feed(&shell, cx, vec![told(&done)]);
    assert_eq!(shared(cx, &totals), None, "it goes when one is done");
}
