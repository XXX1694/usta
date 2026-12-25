use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use super::{BATCH, FRAMES, Frames, steps, wheel, within_budget};
use crate::support::{cockpit, feed, open, open_session, project, session};

const TOLD: usize = 2_000;

fn send(cockpit: &Entity<Cockpit>, events: Vec<BusEvent>, cx: &mut VisualTestContext) {
    let events = events.into_iter().map(ade_core::BusRecv::Event);
    cockpit.update(cx, |cockpit, cx| cockpit.receive(events.collect(), cx));
}

fn streams(
    name: &'static str,
    (cockpit, busy): (&Entity<Cockpit>, &[&TaskSession]),
    from: usize,
    cx: &mut VisualTestContext,
) -> Frames {
    let mut frames = Frames::new(name);
    for at in 0..FRAMES {
        let session = busy[at % busy.len()];
        frames.frame(cx, |cx| send(cockpit, steps(session, from + at, 1), cx));
    }
    frames
}

fn scrolls(name: &'static str, cx: &mut VisualTestContext) -> Frames {
    let mut frames = Frames::new(name);
    for at in 0..FRAMES {
        let by = if at < FRAMES / 2 { 240. } else { -240. };
        frames.frame(cx, |cx| wheel(cx, ids::COMPOSER, by));
    }
    frames
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn two_chats_side_by_side_are_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let splits = session(&harbor, "Uneven splits", AgentStatus::Working);
    let table = session(&harbor, "Invoice table", AgentStatus::Working);
    let sessions = [&splits, &table];
    let known = sessions.map(|session| BusEvent::Session(Arc::new(session.clone())));
    let project = std::iter::once(BusEvent::Project(Arc::new(harbor)));
    feed(&shell, cx, project.chain(known).collect());
    open_session(&shell, cx, splits.id);
    let cockpit = cockpit(&shell, cx);
    for session in sessions {
        for batch in 0..TOLD / BATCH {
            send(&cockpit, steps(session, batch * BATCH, BATCH), cx);
        }
    }

    let alone = "pair_one_chat_1_event_a_frame";
    streams(alone, (&cockpit, &[&splits]), TOLD, cx).report();
    cockpit.update(cx, |cockpit, cx| cockpit.open_beside(table.id, cx));
    for _ in 0..60 {
        Frames::new("").frame(cx, |cx| cx.executor().advance_clock(super::TICK));
    }
    let active = "pair_two_chats_1_event_a_frame_in_the_active";
    let from = TOLD + FRAMES;
    let frames = streams(active, (&cockpit, &[&splits]), from, cx);
    within_budget(frames.report(), "two chats, one of them speaks");
    let both = "pair_two_chats_1_event_a_frame_in_turn";
    let from = from + FRAMES;
    let frames = streams(both, (&cockpit, &sessions), from, cx);
    within_budget(frames.report(), "two chats that speak in turn");
    let frames = scrolls("pair_two_chats_wheel_over_the_box", cx);
    within_budget(frames.report(), "two chats under the wheel");
}
