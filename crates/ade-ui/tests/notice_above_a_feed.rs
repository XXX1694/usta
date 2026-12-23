#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Cause, Limit, TaskSession, TraceEvent, TraceKind, TracePayload, Trouble,
};
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::texts;
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use support::failing::shows;
use support::wakeups::pass;
use support::{feed, open, open_session, project, session, trace};

const SETTLED: usize = 60;

fn message(of: &TaskSession, text: &str) -> TraceEvent {
    trace(of, TraceKind::Message, "Said")
        .with_payload(TracePayload::Text {
            text: text.to_owned(),
        })
        .finished()
}

fn words(at: usize) -> String {
    format!("Message number {at} of the feed.")
}

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext, messages: usize) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut rests = session(&harbor, "Basket total", AgentStatus::Idle);
    rests.tasks.clear();
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(rests.clone())),
    ];
    events.extend((0..messages).map(|at| BusEvent::Trace(Arc::new(message(&rests, &words(at))))));
    feed(&shell, cx, events);
    open_session(&shell, cx, rests.id);
    pass(SETTLED, cx);
    Desk {
        shell,
        session: rests,
        cx,
    }
}

impl Desk<'_> {
    fn is_in_trouble(&mut self, trouble: Option<Trouble>) {
        self.session.trouble = trouble;
        self.session.touch();
        self.session.updated_at += chrono::Duration::milliseconds(5);
        let now = Arc::new(self.session.clone());
        feed(&self.shell, self.cx, vec![BusEvent::Session(now)]);
        pass(SETTLED, self.cx);
    }

    fn top_of(&mut self, at: usize) -> Option<Pixels> {
        let said = words(at);
        self.cx.update(|window, _| {
            let drawn = texts(window);
            let found = drawn.iter().find(|text| text.text() == said);
            found.map(|text| text.bounds().top())
        })
    }
}

#[gpui_kit::test]
fn a_short_feed_stands_still_under_a_notice(cx: &mut TestAppContext) {
    let mut desk = desk(cx, 3);
    let before = desk.top_of(2).unwrap();
    desk.is_in_trouble(Some(Trouble::new(Cause::Limit(Limit::FiveHour))));
    assert!(shows(ids::SESSION_NOTICE, desk.cx));
    assert_eq!(desk.top_of(2), Some(before));
    desk.is_in_trouble(None);
    assert!(!shows(ids::SESSION_NOTICE, desk.cx));
    assert_eq!(desk.top_of(2), Some(before));
}

#[gpui_kit::test]
fn a_long_feed_makes_room_once_and_does_not_fall_back(cx: &mut TestAppContext) {
    const MANY: usize = 60;
    let mut desk = desk(cx, MANY);
    let last = MANY - 1;
    let before = desk.top_of(last).unwrap();
    desk.is_in_trouble(Some(Trouble::new(Cause::Limit(Limit::FiveHour))));
    let with_notice = desk.top_of(last).unwrap();
    assert!(with_notice < before, "its end stays in sight");
    desk.is_in_trouble(None);
    assert_eq!(
        desk.top_of(last),
        Some(with_notice),
        "the text stands still"
    );
}
