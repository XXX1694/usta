mod stands;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, Project, QuestionAnswer, SessionId,
    SessionTask, Stage, TaskSession, TaskState, TraceEvent, TraceKind, TracePayload, UserReply,
};
use gpui_kit::base::Root;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext as _, ElementId, Entity, TestAppContext, VisualTestContext, px, size as sized,
};

use crate::cockpit::{CenterView, HomeKey};
use crate::tokens::home;
use crate::{Shell, ids};

const TICK: Duration = Duration::from_millis(17);
const RESTED: usize = 40;
const LONGEST_WALK: usize = 20;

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

    fn press(&mut self, keys: &str) {
        self.cx.update(|window, cx| window.press(keys, cx));
        self.pass(1);
    }

    fn is_on(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| {
            window
                .try_find(id)
                .is_some_and(|it| it.focused() == Some(true))
        })
    }

    fn told(&mut self) -> Option<UserReply> {
        match self.replies.try_recv() {
            Some(BusRecv::Event(BusEvent::Reply(reply))) => Some((*reply).clone()),
            _ => None,
        }
    }
}

fn two_who_wait(cx: &mut TestAppContext) -> (Desk<'_>, TaskSession, TaskSession) {
    let mut desk = desk(cx);
    let port = desk.session("Choose a port", AgentStatus::NeedsYou);
    let install = desk.session("Install it", AgentStatus::NeedsYou);
    desk.hears(vec![
        told(&port),
        question(&port),
        told(&install),
        request(&install),
    ]);
    (desk, port, install)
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
        about: Vec::new(),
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

fn chosen(reply: Option<UserReply>) -> Option<(SessionId, usize)> {
    match reply? {
        UserReply::Question {
            session_id,
            answer: QuestionAnswer::Chosen { index },
            ..
        } => Some((session_id, index)),
        _ => None,
    }
}

#[gpui_kit::test]
fn a_question_is_answered_on_home_once_it_has_stood_for_a_moment(cx: &mut TestAppContext) {
    let (mut desk, port, install) = two_who_wait(cx);
    desk.click(ids::home_option(port.id, 1));
    assert_eq!(desk.told(), None, "it came under the pointer just now");
    desk.pass(RESTED);
    desk.click(ids::home_option(port.id, 1));
    assert_eq!(chosen(desk.told()), Some((port.id, 1)));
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
fn a_number_goes_to_its_answer_and_enter_gives_it(cx: &mut TestAppContext) {
    let (mut desk, port, install) = two_who_wait(cx);
    desk.pass(RESTED);
    for _ in 0..LONGEST_WALK {
        if desk.is_on(ids::home_option(port.id, 0)) {
            break;
        }
        desk.press("tab");
    }
    assert!(desk.is_on(ids::home_option(port.id, 0)));
    desk.press("2");
    assert!(desk.is_on(ids::home_option(port.id, 1)));
    desk.press("9");
    assert!(desk.is_on(ids::home_option(port.id, 1)), "there are two");
    assert_eq!(desk.told(), None);
    desk.press("enter");
    assert_eq!(chosen(desk.told()), Some((port.id, 1)));
    desk.press("enter");
    assert!(desk.sees(ids::home_option(port.id, 1)), "it is still Home");

    let mut goes_on = port.clone();
    goes_on.agent_status = AgentStatus::Working;
    desk.hears(vec![told(&goes_on)]);
    desk.pass(RESTED);
    let row = |session: &TaskSession| ids::session_menu("home", session.id);
    assert!(desk.is_on(row(&install)), "the keyboard is on the next one");
    desk.press("1");
    assert!(desk.is_on(row(&install)), "it has no answers to walk");
    desk.press("down");
    assert!(desk.is_on(row(&port)));
}

#[gpui_kit::test]
fn a_question_that_comes_much_later_does_not_take_the_keyboard(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let port = desk.session("Choose a port", AgentStatus::NeedsYou);
    let install = desk.session("Install it", AgentStatus::Working);
    desk.hears(vec![told(&port), question(&port), told(&install)]);
    desk.pass(RESTED);
    for _ in 0..LONGEST_WALK {
        if desk.is_on(ids::home_option(port.id, 0)) {
            break;
        }
        desk.press("tab");
    }
    desk.press("enter");
    assert_eq!(chosen(desk.told()), Some((port.id, 0)));
    let mut goes_on = port.clone();
    goes_on.agent_status = AgentStatus::Working;
    desk.hears(vec![told(&goes_on)]);
    desk.pass(RESTED);
    let row = ids::session_menu("home", port.id);
    assert!(desk.is_on(row.clone()));

    let mut asks = install.clone();
    asks.agent_status = AgentStatus::NeedsYou;
    desk.hears(vec![told(&asks), request(&asks)]);
    desk.pass(RESTED);
    assert!(desk.sees(ids::home_answer(install.id)));
    assert!(desk.is_on(row), "it stays where the person left it");
}

#[gpui_kit::test]
fn who_waits_is_named_once_and_opens_in_the_same_place(cx: &mut TestAppContext) {
    let (mut desk, port, install) = two_who_wait(cx);
    let head = |desk: &mut Desk<'_>, id| {
        let row = ids::session_menu("home", id);
        desk.cx.update(|window, _| window.find(row).bounds().top())
    };
    assert!(!desk.sees(ids::home_card(port.id)), "it is open");
    assert!(desk.sees(ids::home_card(install.id)));
    let place = head(&mut desk, port.id);
    desk.click(ids::home_card(install.id));
    desk.pass(RESTED);
    assert_eq!(head(&mut desk, install.id), place);
    assert!(desk.sees(ids::home_answer(install.id)));
    assert!(!desk.sees(ids::home_card(install.id)));
    assert!(
        desk.sees(ids::home_card(port.id)),
        "it went down into a row"
    );
    assert!(!desk.sees(ids::home_option(port.id, 0)));
}

#[gpui_kit::test]
fn a_request_is_read_in_the_chat(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let install = desk.session("Install it", AgentStatus::NeedsYou);
    desk.hears(vec![told(&install), request(&install)]);
    desk.pass(RESTED);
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
    let height = |desk: &mut Desk<'_>| {
        let line = ids::home_card(works.id);
        desk.cx
            .update(|window, _| window.find(line).bounds().size.height)
    };
    assert_eq!(height(&mut desk), home::LINE);
    desk.cx.simulate_resize(sized(px(880.), px(640.)));
    desk.pass(1);
    assert_eq!(height(&mut desk), home::LINE_TWO, "its words go below it");
    desk.click(ids::home_card(works.id));
    desk.shell.read_with(desk.cx, |shell, cx| {
        assert_eq!(shell.cockpit().read(cx).shown_session(), Some(works.id));
    });
}

#[gpui_kit::test]
fn a_section_stands_only_with_somebody_in_it_and_folds_after_six(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let section = |key: HomeKey| ids::home_section(key.name());
    let working: Vec<TaskSession> = (0..9)
        .map(|at| desk.session(&format!("Task {at}"), AgentStatus::Working))
        .collect();
    desk.hears(working.iter().map(told).collect());
    desk.pass(RESTED);
    assert!(desk.sees(section(HomeKey::Working)));
    assert!(!desk.sees(section(HomeKey::Review)));
    assert!(!desk.sees(section(HomeKey::Idle)));
    let shown = |desk: &mut Desk<'_>| {
        let cards = working.iter().map(|session| ids::home_card(session.id));
        cards.filter(|card| desk.sees(card.clone())).count()
    };
    assert_eq!(shown(&mut desk), 6);
    let more = ids::home_more(HomeKey::Working.name());
    desk.click(more.clone());
    desk.pass(RESTED);
    assert_eq!(shown(&mut desk), 9);
    desk.click(more);
    desk.pass(RESTED);
    assert_eq!(shown(&mut desk), 6);

    let mut ready = working[0].clone();
    ready.agent_status = AgentStatus::ReadyForReview;
    ready.diff.files = 1;
    desk.hears(vec![told(&ready)]);
    desk.pass(RESTED);
    assert!(desk.sees(section(HomeKey::Review)));
    assert!(desk.sees(ids::home_review(ready.id)), "without a pointer");
}

#[gpui_kit::test]
fn a_request_is_told_whole_only_while_few_wait(cx: &mut TestAppContext) {
    let (mut desk, _, install) = two_who_wait(cx);
    desk.pass(RESTED);
    let height = |desk: &mut Desk<'_>| {
        let card = ids::home_card(install.id);
        desk.cx
            .update(|window, _| window.find(card).bounds().size.height)
    };
    assert!(height(&mut desk) > home::LINE_TWO, "its command is shown");
    assert!(desk.sees(ids::home_answer(install.id)));
    let third = desk.session("Rename it", AgentStatus::NeedsYou);
    desk.hears(vec![told(&third)]);
    desk.pass(RESTED);
    assert_eq!(height(&mut desk), home::LINE);
    assert!(
        desk.sees(ids::home_answer(install.id)),
        "still one step away"
    );
}

#[gpui_kit::test]
fn a_row_of_who_works_tells_the_step_and_what_is_left(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut works = desk.session("Uneven splits", AgentStatus::Working);
    works.tasks = ["Weights", "The form", "Tests"]
        .map(SessionTask::new)
        .to_vec();
    works.tasks[0].state = TaskState::Done;
    works.tasks[1].state = TaskState::InProgress;
    works.diff.added = 99;
    works.diff.removed = 10;
    works.diff.files = 2;
    let asks = desk.session("Rename it", AgentStatus::Working);
    desk.hears(vec![told(&works), told(&asks)]);
    desk.pass(RESTED);
    let said = desk.cx.update(|window, _| {
        let drawn = texts(window);
        let on_home = drawn
            .iter()
            .filter(|text| text.path().contains(&ids::HOME_SCROLL.into()));
        let said: Vec<String> = on_home.map(|text| text.text().to_owned()).collect();
        said.join("|")
    });
    assert!(said.contains("1/3"), "{said}");
    let row = ids::session_menu("home", works.id);
    let name = desk.cx.update(|window, _| {
        let row = window.find(row);
        row.label().map(str::to_owned)
    });
    assert_eq!(
        name.as_deref(),
        Some("Uneven splits, working, step 2 of 3, The form, 99 added, 10 removed")
    );
}
