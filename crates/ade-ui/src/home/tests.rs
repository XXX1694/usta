use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, Project, QuestionAnswer, Stage,
    TaskSession, TraceEvent, TraceKind, TracePayload, UserReply,
};
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext as _, ElementId, Entity, TestAppContext, VisualTestContext, px, size as sized,
};

use crate::cockpit::CenterView;
use crate::tokens::size;
use crate::{Shell, ids};

const TICK: Duration = Duration::from_millis(17);
const RESTED: usize = 40;

struct Desk<'a> {
    shell: Entity<Shell>,
    replies: BusSubscription,
    project: Project,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    cx.update(gpui_kit::init);
    let bus = EventBus::new(64);
    let replies = bus.subscribe();
    let built = Rc::new(RefCell::new(None));
    let slot = Rc::clone(&built);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(None, Some(bus), window, cx));
        *slot.borrow_mut() = Some(shell.clone());
        Root::new(shell, window, cx)
    });
    cx.simulate_resize(sized(px(1440.), px(900.)));
    let shell = built.borrow_mut().take().expect("the shell is built");
    Desk {
        shell,
        replies,
        project: Project::new("harbor_app", "/work/harbor_app"),
        cx,
    }
}

impl Desk<'_> {
    fn hears(&mut self, events: Vec<BusEvent>) {
        let cockpit = self.shell.read_with(self.cx, |it, _| it.cockpit().clone());
        let project = BusEvent::Project(Arc::new(self.project.clone()));
        let events = std::iter::once(project).chain(events);
        cockpit.update(self.cx, |cockpit, cx| {
            cockpit.receive(events.map(BusRecv::Event).collect(), cx);
        });
        self.pass(1);
    }

    fn session(&self, title: &str, status: AgentStatus) -> TaskSession {
        TaskSession::new(title, "Do it", self.project.root.clone())
            .with_project(self.project.id)
            .with_agent_status(status)
    }

    fn pass(&mut self, ticks: usize) {
        for _ in 0..ticks {
            self.cx.executor().advance_clock(TICK);
            self.cx.update(|window, cx| window.simulate_next_frame(cx));
            self.cx.run_until_parked();
            self.cx.update(|window, cx| window.render_frame(cx));
        }
    }

    fn sees(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn click(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        self.pass(1);
    }

    fn told(&mut self) -> Option<UserReply> {
        match self.replies.try_recv() {
            Some(BusRecv::Event(BusEvent::Reply(reply))) => Some((*reply).clone()),
            _ => None,
        }
    }
}

fn told(session: &TaskSession) -> BusEvent {
    BusEvent::Session(Arc::new(session.clone()))
}

fn asks(session: &TaskSession, kind: TraceKind, payload: TracePayload) -> BusEvent {
    let event = TraceEvent::new(session.id, Stage::Direct, "claude", kind, "asks");
    BusEvent::Trace(Arc::new(event.with_payload(payload)))
}

fn question(session: &TaskSession) -> BusEvent {
    let payload = TracePayload::Question {
        request_id: "r1".to_owned(),
        question: "Which port?".to_owned(),
        options: vec!["3000".to_owned(), "8080".to_owned()],
        answer: None,
    };
    asks(session, TraceKind::Question, payload)
}

fn request(session: &TaskSession) -> BusEvent {
    let payload = TracePayload::Permission {
        request_id: "r2".to_owned(),
        tool: "Bash".to_owned(),
        detail: "npm install".to_owned(),
        asked: None,
        decision: None,
    };
    asks(session, TraceKind::Permission, payload)
}

#[gpui_kit::test]
fn a_question_is_answered_on_home_once_it_has_stood_for_a_moment(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let port = desk.session("Choose a port", AgentStatus::NeedsYou);
    let install = desk.session("Install it", AgentStatus::NeedsYou);
    desk.hears(vec![
        told(&port),
        question(&port),
        told(&install),
        request(&install),
    ]);
    assert!(desk.sees(ids::HOME_ASK_NEXT), "one of two");
    desk.click(ids::home_option(port.id, 1));
    assert_eq!(desk.told(), None, "it came under the pointer just now");
    desk.pass(RESTED);
    desk.click(ids::home_option(port.id, 1));
    let answer = QuestionAnswer::Chosen { index: 1 };
    let told_to = |reply| match reply {
        Some(UserReply::Question {
            session_id,
            answer: given,
            ..
        }) => (session_id, given) == (port.id, answer),
        _ => false,
    };
    assert!(told_to(desk.told()));
    desk.click(ids::home_option(port.id, 0));
    assert_eq!(desk.told(), None, "an answer is given once");

    let mut goes_on = port.clone();
    goes_on.agent_status = AgentStatus::Working;
    desk.hears(vec![told(&goes_on)]);
    assert!(
        desk.sees(ids::home_option(port.id, 1)),
        "the answer stands for a moment"
    );
    desk.pass(RESTED);
    assert!(!desk.sees(ids::home_option(port.id, 1)));
    assert!(desk.sees(ids::home_answer(install.id)), "the next one asks");
    assert!(desk.sees(ids::home_card(port.id)), "it is a line now");
}

#[gpui_kit::test]
fn a_request_is_read_in_the_chat(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let install = desk.session("Install it", AgentStatus::NeedsYou);
    desk.hears(vec![told(&install), request(&install)]);
    desk.pass(RESTED);
    assert!(!desk.sees(ids::HOME_ASK_NEXT), "it is the only one");
    desk.click(ids::home_answer(install.id));
    let view = desk
        .shell
        .read_with(desk.cx, |shell, cx| shell.cockpit().read(cx).view());
    assert_eq!(view, CenterView::Session);
    assert_eq!(desk.told(), None);
}

#[gpui_kit::test]
fn who_does_not_ask_is_one_line_and_what_waits_stands_first(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    let ready = desk.session("Rename it", AgentStatus::ReadyForReview);
    let waits = desk.session("Choose a port", AgentStatus::NeedsYou);
    desk.hears(vec![told(&works), told(&ready), told(&waits)]);
    let places = [waits.id, works.id, ready.id].map(|id| {
        let row = ids::session_menu("home", id);
        desk.cx.update(|window, _| window.find(row).bounds())
    });
    assert!(places.is_sorted_by(|one, next| one.bottom() <= next.top()));
    for id in [works.id, ready.id] {
        let line = desk
            .cx
            .update(|window, _| window.find(ids::home_card(id)).bounds());
        assert_eq!(line.size.height, size::ROW_LG);
    }
    desk.click(ids::home_card(works.id));
    desk.shell.read_with(desk.cx, |shell, cx| {
        assert_eq!(shell.cockpit().read(cx).shown_session(), Some(works.id));
    });
}
