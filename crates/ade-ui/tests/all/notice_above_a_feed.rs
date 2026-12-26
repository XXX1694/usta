use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, Cause, EventId, Limit, TaskSession, TraceEvent, TraceKind,
    TracePayload, Trouble,
};
use ade_ui::{Shell, ids, layout_memory};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::failing::shows;
use crate::support::pointer::bounds;
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, open, open_session, project, session, trace};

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
    cx.simulate_resize(size(px(1100.), px(760.)));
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

    fn is_told(&mut self, told: Vec<BusEvent>) {
        let told = told.into_iter().map(BusRecv::Event).collect();
        cockpit(&self.shell, self.cx).update(self.cx, |cockpit, cx| cockpit.receive(told, cx));
    }

    fn watched(&mut self, prompt: EventId) -> Rc<RefCell<Vec<Pixels>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let (tops, view) = (Rc::clone(&seen), self.shell.clone());
        self.cx.update(|window, cx| {
            let session = view.read(cx).session().clone();
            let watch = window.observe(&session, cx, move |_, window, _| {
                let drawn = window.try_find(ids::prompt(prompt));
                tops.borrow_mut()
                    .extend(drawn.map(|drawn| drawn.bounds().top()));
            });
            watch.detach();
        });
        seen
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

#[gpui_kit::test]
fn not_one_frame_loses_the_text_when_a_notice_comes_and_goes(cx: &mut TestAppContext) {
    let mut desk = desk(cx, 0);
    let now = |session: &TaskSession| BusEvent::Session(Arc::new(session.clone()));
    let prompt = trace(&desk.session, TraceKind::Prompt, &words(0));
    let prompt = prompt.with_payload(TracePayload::Text { text: words(0) });
    let (asked, prompt) = (prompt.id, prompt.finished());
    desk.session.agent_status = AgentStatus::Working;
    desk.session.prompt = words(0);
    desk.session.touch();
    let events = vec![BusEvent::Trace(Arc::new(prompt)), now(&desk.session)];
    desk.is_told(events);
    pass(SETTLED, desk.cx);
    let top = |desk: &mut Desk| bounds(desk.cx, ids::prompt(asked)).map(|prompt| prompt.top());
    let before = top(&mut desk);

    let limit = Trouble::new(Cause::Limit(Limit::FiveHour));
    let stopped = trace(&desk.session, TraceKind::Error, &limit.cause.brief()).finished();
    desk.session.agent_status = AgentStatus::NeedsYou;
    desk.session.trouble = Some(limit);
    desk.session.updated_at += chrono::Duration::milliseconds(5);
    let seen = desk.watched(asked);
    let events = vec![BusEvent::Trace(Arc::new(stopped)), now(&desk.session)];
    desk.is_told(events);
    assert!(shows(ids::SESSION_NOTICE, desk.cx));
    assert_eq!(top(&mut desk), before, "when it comes, {:?}", seen.borrow());
    pass(SETTLED, desk.cx);

    let goes_on = trace(&desk.session, TraceKind::Prompt, "continue").finished();
    let id = goes_on.id;
    desk.cx
        .update(|_, cx| layout_memory::change(cx, |kept| kept.went_on.push(id)));
    desk.session.agent_status = AgentStatus::Working;
    desk.session.trouble = None;
    desk.session.updated_at += chrono::Duration::milliseconds(5);
    let events = vec![BusEvent::Trace(Arc::new(goes_on)), now(&desk.session)];
    desk.is_told(events);
    assert!(!shows(ids::SESSION_NOTICE, desk.cx));
    assert_eq!(top(&mut desk), before, "when it goes, {:?}", seen.borrow());
    let seen = seen.borrow();
    assert!(seen.iter().all(|top| Some(*top) == before), "{seen:?}");
}
