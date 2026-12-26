use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, EventId, GateStatus, Moment, Project, Proof, ProvenChange, ProvenCheck,
    SessionId, SessionTask, TaskSession, TaskState, TraceEvent, TraceKind, TracePayload,
};
use ade_git::Checkpoints;
use ade_ui::closed::as_in_a_release;
use ade_ui::cockpit::PanelTab;
use ade_ui::workline::{Drawn, Sign, Tail};
use ade_ui::{Shell, ids};
use ade_words::Told;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point, px,
    size,
};

use crate::pages::{chat_of, in_time, spoken};
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::repo::Repo;
use crate::support::wakeups::{live_for, watch};
use crate::support::{
    cockpit, feed, frame, open, open_session, project, session, trace, wait_until,
};

const WORDS_IN_A_TURN: usize = 12;
const SETTLED: Duration = Duration::from_secs(2);
const TOLD_AFTER: Duration = Duration::from_millis(500);
const A_PROOF_COMES_WITHIN: Duration = Duration::from_millis(3_100);

fn edit(of: &TaskSession, path: &str) -> TraceEvent {
    trace(of, TraceKind::FileEdit, "Edit").with_payload(TracePayload::FileEdit {
        path: path.to_owned(),
        added: 4,
        removed: 1,
        diff: String::new(),
    })
}

fn gate(of: &TaskSession, passed: bool) -> TraceEvent {
    trace(of, TraceKind::GateCheck, "tests").with_payload(TracePayload::Gate {
        check: "tests".to_owned(),
        command: "make test".to_owned(),
        status: match passed {
            true => GateStatus::Passed,
            false => GateStatus::Failed,
        },
        output: String::new(),
        ended: None,
    })
}

fn talk(of: &TaskSession, requests: usize) -> Vec<TraceEvent> {
    let turns = (0..requests).flat_map(|number| {
        let mut turn = vec![spoken(of, TraceKind::Prompt, format!("task {number}"))];
        let words = (0..WORDS_IN_A_TURN).map(|word| format!("words {number}.{word}"));
        turn.extend(words.map(|words| spoken(of, TraceKind::Message, words)));
        turn.push(edit(of, "lib/cart.rs"));
        if number % 2 == 0 {
            turn.push(gate(of, number % 4 == 0));
        }
        turn
    });
    turns.collect()
}

fn drawn(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Drawn {
    let line = shell.read_with(cx, |shell, cx| shell.session().read(cx).line().clone());
    line.read_with(cx, |line, cx| line.drawn(cx))
        .expect("the line stands")
}

fn signs(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<Sign> {
    drawn(shell, cx)
        .marks
        .iter()
        .map(|mark| mark.sign)
        .collect()
}

fn place(shell: &Entity<Shell>, request: usize, cx: &mut VisualTestContext) -> Point<Pixels> {
    let line = shell.read_with(cx, |shell, cx| shell.session().read(cx).line().clone());
    let places = line.read_with(cx, |line, _| line.places());
    let band = bounds(cx, ids::LINE).expect("the line stands");
    point(band.left() + places[request], band.center().y)
}

fn asked(events: &[TraceEvent]) -> Vec<EventId> {
    let asked = events.iter().filter(|it| it.kind == TraceKind::Prompt);
    asked.map(|it| it.id).collect()
}

fn from_the_top(request: EventId, cx: &mut VisualTestContext) -> Option<Pixels> {
    let feed = bounds(cx, ids::SESSION_TIMELINE)?;
    Some(bounds(cx, ids::prompt(request))?.top() - feed.top())
}

fn is_at_the_top(request: EventId, cx: &mut VisualTestContext) -> bool {
    from_the_top(request, cx).is_some_and(|below| below >= px(0.) && below < px(80.))
}

#[gpui_kit::test]
fn every_request_is_a_sign_of_what_came_of_it(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, |of| talk(of, 5), cx);
    let told = signs(&chat.shell, cx);
    let (passed, open, fell) = (Sign::Passed, Sign::NotChecked, Sign::Fell);
    assert_eq!(told, [passed, open, fell, open, passed]);
    assert!(bounds(cx, ids::LINE).is_some() && bounds(cx, ids::TASKS_TOGGLE).is_none());
}

#[gpui_kit::test]
fn a_release_draws_the_line(cx: &mut TestAppContext) {
    as_in_a_release(|| {
        let (_, cx) = chat_of(AgentStatus::Done, |of| talk(of, 3), cx);
        assert!(bounds(cx, ids::LINE).is_some());
    });
}

#[gpui_kit::test]
fn the_requests_before_the_page_are_there_too(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, |of| talk(of, 60), cx);
    assert!(chat.has_earlier(cx));
    assert_eq!(signs(&chat.shell, cx).len(), 60);
    let first = asked(&chat.events)[0];
    let at = place(&chat.shell, 0, cx);
    click_on(cx, at);
    for _ in 0..4 {
        frame(cx);
    }
    assert!(is_at_the_top(first, cx), "it was read from the store");
}

#[gpui_kit::test]
fn a_click_leads_the_chat_and_the_end_brings_it_back(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Working, |of| talk(of, 6), cx);
    let requests = asked(&chat.events);
    for request in [2, 4, 1] {
        let at = place(&chat.shell, request, cx);
        click_on(cx, at);
        frame(cx);
        assert!(is_at_the_top(requests[request], cx), "request {request}");
    }
    assert!(bounds(cx, ids::JUMP_TO_LATEST).is_some());
    let end = place(&chat.shell, 5, cx) + point(px(30.), px(0.));
    click_on(cx, end);
    frame(cx);
    assert!(
        bounds(cx, ids::JUMP_TO_LATEST).is_none(),
        "it follows again"
    );
}

#[gpui_kit::test]
fn the_chat_goes_with_the_pointer(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, |of| talk(of, 6), cx);
    let requests = asked(&chat.events);
    let from = place(&chat.shell, 5, cx);
    let none = Modifiers::default();
    cx.simulate_mouse_move(from, None, none);
    frame(cx);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    frame(cx);
    for request in [4, 2, 0] {
        let below = point(px(0.), px(60.));
        let at = place(&chat.shell, request, cx) + below;
        cx.simulate_mouse_move(at, MouseButton::Left, none);
        frame(cx);
        assert!(is_at_the_top(requests[request], cx), "led to {request}");
        live_for(TOLD_AFTER, cx);
        assert!(bounds(cx, ids::LINE_TOLD).is_none(), "the chat tells it");
    }
    let at = place(&chat.shell, 0, cx) + point(px(0.), px(60.));
    cx.simulate_mouse_up(at, MouseButton::Left, none);
    frame(cx);
    let elsewhere = place(&chat.shell, 3, cx) + point(px(0.), px(90.));
    cx.simulate_mouse_move(elsewhere, None, none);
    frame(cx);
    assert!(is_at_the_top(requests[0], cx), "it stays where it was led");
    live_for(TOLD_AFTER, cx);
    assert!(bounds(cx, ids::LINE_TOLD).is_none());
}

#[gpui_kit::test]
fn the_hint_tells_the_request_and_its_facts(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, |of| talk(of, 5), cx);
    live_for(SETTLED, cx);
    let at = place(&chat.shell, 2, cx);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    frame(cx);
    assert!(bounds(cx, ids::LINE_TOLD).is_none(), "not on the way past");
    live_for(TOLD_AFTER, cx);
    frame(cx);
    let plate = bounds(cx, ids::LINE_TOLD).expect("the hint came");
    let all = cx.update(|window, _| texts(window));
    let told: Vec<String> = all.iter().map(|it| it.text().to_owned()).collect();
    for words in ["task 2", "tests failed · 1 file +4 −1"] {
        assert!(
            told.iter().any(|it| it.contains(words)),
            "{words}: {told:?}"
        );
    }
    let band = bounds(cx, ids::LINE).unwrap();
    assert!(plate.top() > band.bottom());
}

#[gpui_kit::test]
fn the_line_is_one_stop_of_the_keyboard(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, |of| talk(of, 6), cx);
    bind(&chat.shell, cx);
    let requests = asked(&chat.events);
    press(cx, "cmd-l");
    let mut stops = 0;
    while !has_focus(cx, ids::LINE_KEYS) {
        press(cx, "shift-tab");
        stops += 1;
        assert!(stops < 20, "Tab never comes to the line");
    }
    for key in ["left", "left", "left", "right"] {
        press(cx, key);
    }
    assert!(bounds(cx, ids::LINE_TOLD).is_some());
    press(cx, "enter");
    assert!(is_at_the_top(requests[3], cx));
    assert!(bounds(cx, ids::LINE_TOLD).is_none(), "the chat tells it");
    press(cx, "home");
    press(cx, "enter");
    assert!(is_at_the_top(requests[0], cx));
    press(cx, "escape");
    assert!(!has_focus(cx, ids::LINE_KEYS));
    assert!(bounds(cx, ids::LINE_TOLD).is_none());
}

#[gpui_kit::test]
fn keys_go_from_request_to_request(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, |of| talk(of, 5), cx);
    bind(&chat.shell, cx);
    let requests = asked(&chat.events);
    press(cx, "cmd-l");
    press(cx, "cmd-alt-up");
    let mut here = requests.iter();
    let here = here.position(|request| is_at_the_top(*request, cx));
    let here = here.expect("a request stands at the top");
    assert!(here > 0, "the end was read before");
    for request in (0..here).rev() {
        press(cx, "cmd-alt-up");
        assert!(is_at_the_top(requests[request], cx), "back to {request}");
    }
    press(cx, "cmd-alt-up");
    assert!(
        is_at_the_top(requests[0], cx),
        "nothing is before the first"
    );
    press(cx, "cmd-alt-down");
    assert!(is_at_the_top(requests[1], cx));
}

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let session = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let said = vec![
        spoken(&session, TraceKind::Prompt, "Lock it".to_owned()),
        edit(&session, "lib/lock.rs"),
        spoken(
            &session,
            TraceKind::Message,
            "The basket is locked".to_owned(),
        ),
    ];
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    let said = in_time(said).into_iter();
    events.extend(said.map(|event| BusEvent::Trace(Arc::new(event))));
    feed(&shell, cx, events);
    open_session(&shell, cx, session.id);
    Desk { shell, session, cx }
}

impl Desk<'_> {
    fn is(&mut self, change: impl FnOnce(&mut TaskSession)) {
        change(&mut self.session);
        self.session.updated_at += chrono::Duration::milliseconds(5);
        let session = BusEvent::Session(Arc::new(self.session.clone()));
        feed(&self.shell, self.cx, vec![session]);
    }

    fn proves(&mut self, ran: Option<bool>, is_edited_since: bool) {
        let cockpit = cockpit(&self.shell, self.cx);
        let began = cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.line_of(self.session.id).unwrap().requests()[0].at
        });
        let mut proof = Proof::begins(self.session.id, "Lock it", began);
        proof.changes.push(ProvenChange {
            path: "lib/lock.rs".to_owned(),
            added: 4,
            removed: 1,
        });
        let at = began + chrono::Duration::seconds(5);
        proof.ran.extend(ran.map(|passed| ProvenCheck {
            name: String::new(),
            command: "cargo test".to_owned(),
            passed,
            ended: None,
            at,
            started_at: at,
            is_outdated: is_edited_since,
            is_from_earlier: false,
            suites: Vec::new(),
            is_part: false,
        }));
        feed(&self.shell, self.cx, vec![BusEvent::Proof(Arc::new(proof))]);
    }

    fn hears(&mut self, event: TraceEvent) {
        let event = BusEvent::Trace(Arc::new(event.finished()));
        feed(&self.shell, self.cx, vec![event]);
    }

    fn says(&mut self, words: &str) {
        let said = spoken(&self.session, TraceKind::Message, words.to_owned());
        self.hears(said);
    }

    fn is_asked(&mut self, words: &str) {
        let asked = spoken(&self.session, TraceKind::Prompt, words.to_owned());
        self.hears(asked);
    }

    fn state(&mut self) -> String {
        frame(self.cx);
        let row = ids::sidebar_session(self.session.id);
        let said = self.cx.update(|window, _| {
            let row = window.find(row);
            row.label().unwrap_or_default().to_owned()
        });
        let name = format!("{}, ", self.session.title);
        said.strip_prefix(&name).unwrap_or(&said).to_owned()
    }

    fn last(&mut self) -> Sign {
        *signs(&self.shell, self.cx).last().unwrap()
    }

    fn stands(&mut self, why: &'static str) -> (&'static str, String, Sign) {
        (why, self.state(), self.last())
    }
}

#[gpui_kit::test]
fn the_last_sign_is_the_word_of_the_state(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.is(|session| session.tasks.clear());
    let mut seen = vec![desk.stands("nobody said")];
    for (why, gate, status) in [
        (
            "the checks passed",
            GateStatus::Passed,
            AgentStatus::ReadyForReview,
        ),
        (
            "the checks fell",
            GateStatus::Failed,
            AgentStatus::GateFailed,
        ),
        ("they run", GateStatus::Running, AgentStatus::Working),
        ("it repairs", GateStatus::Failed, AgentStatus::Working),
        ("it goes on", GateStatus::Passed, AgentStatus::Working),
        ("it asks", GateStatus::NotRun, AgentStatus::NeedsYou),
        ("the proof is made", GateStatus::NotRun, AgentStatus::Idle),
    ] {
        desk.is(|session| (session.gate_status, session.agent_status) = (gate, status));
        seen.push(desk.stands(why));
    }
    live_for(A_PROOF_COMES_WITHIN, desk.cx);
    seen.push(desk.stands("no proof came"));
    for (why, ran, is_edited_since) in [
        ("its tests passed", Some(true), false),
        ("edited since", Some(true), true),
        ("its tests fell", Some(false), false),
        ("it ran nothing", None, false),
    ] {
        desk.proves(ran, is_edited_since);
        seen.push(desk.stands(why));
    }
    desk.proves(Some(true), false);
    desk.is_asked("What did you do?");
    desk.says("I locked the basket");
    seen.push(desk.stands("a question after tests that passed"));
    desk.proves(Some(false), false);
    seen.push(desk.stands("a question after tests that fell"));
    desk.says("Shall I drop the old lock?");
    desk.is(|session| session.agent_status = AgentStatus::Idle);
    seen.push(desk.stands("it asks in words"));
    assert!(drawn(&desk.shell, desk.cx).waits);
    desk.is_asked("Drop it");
    desk.is(|session| session.agent_status = AgentStatus::Working);
    desk.hears(edit(&desk.session, "lib/old_lock.rs"));
    desk.is(|session| {
        session.agent_status = AgentStatus::Idle;
        session.does(Told::Interrupted);
    });
    seen.push(desk.stands("a person stopped it"));

    let (unchecked, thinks) = ("Finished, not checked", "working, thinking");
    let (answered, asks) = ("Answered, no files changed", "needs you, Asks you");
    let told = [
        ("nobody said", unchecked, Sign::NotChecked),
        ("the checks passed", "Ready, checks passed", Sign::Passed),
        ("the checks fell", "needs you, Checks failed", Sign::Fell),
        ("they run", thinks, Sign::Now),
        ("it repairs", thinks, Sign::Now),
        ("it goes on", thinks, Sign::Now),
        ("it asks", "needs you, Needs you", Sign::Now),
        ("the proof is made", thinks, Sign::Now),
        ("no proof came", unchecked, Sign::NotChecked),
        ("its tests passed", "Ready, tests passed", Sign::Passed),
        ("edited since", unchecked, Sign::NotChecked),
        ("its tests fell", "needs you, Tests failed", Sign::Fell),
        ("it ran nothing", unchecked, Sign::NotChecked),
        ("a question after tests that passed", answered, Sign::Said),
        ("a question after tests that fell", answered, Sign::Said),
        ("it asks in words", asks, Sign::Now),
        ("a person stopped it", "You stopped it", Sign::NotChecked),
    ];
    let told = told.map(|(why, state, sign)| (why, state.to_owned(), sign));
    let apart: Vec<_> = seen
        .iter()
        .zip(&told)
        .filter(|(is, was)| is != was)
        .collect();
    assert!(apart.is_empty(), "it is, it should be: {apart:#?}");
    assert_eq!(seen.len(), told.len());
}

#[gpui_kit::test]
fn a_turn_grows_by_its_plan_or_by_its_steps(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let step = |state| {
        let mut step = SessionTask::new("A step");
        step.state = state;
        step
    };
    let (done, open) = (TaskState::Done, TaskState::Pending);
    desk.is(|session| {
        session.agent_status = AgentStatus::Working;
        session.tasks = [done, done, open, open].map(step).into();
    });
    let tail = |desk: &mut Desk<'_>| drawn(&desk.shell, desk.cx).tail;
    assert_eq!(tail(&mut desk), Some(Tail::Parts { done: 2, all: 4 }));
    desk.is(|session| {
        session.tasks = (0..12)
            .map(|at| step(if at < 3 { done } else { open }))
            .collect();
    });
    assert_eq!(tail(&mut desk), Some(Tail::Share(3.5 / 12.)));
    desk.is(|session| session.tasks = vec![step(done)]);
    let Some(Tail::Share(before)) = tail(&mut desk) else {
        panic!("a turn without a plan grows");
    };
    let said = spoken(&desk.session, TraceKind::Message, "More".to_owned()).finished();
    let said = BusEvent::Trace(Arc::new(said));
    feed(&desk.shell, desk.cx, vec![said]);
    let Some(Tail::Share(after)) = tail(&mut desk) else {
        panic!("a turn without a plan grows");
    };
    assert!(before < after && after < 1., "{before} {after}");
}

fn draws_the_chat(cx: &mut VisualTestContext) -> bool {
    cx.run_until_parked();
    cx.update(|window, _| {
        let texts = texts(window);
        texts.iter().any(|text| text.text().contains("basket"))
    })
}

#[gpui_kit::test]
fn pointing_at_the_line_does_not_draw_the_chat(cx: &mut TestAppContext) {
    let desk = desk(cx);
    let Desk { shell, cx, .. } = desk;
    live_for(SETTLED, cx);
    let at = place(&shell, 0, cx);
    let none = Modifiers::default();
    cx.simulate_mouse_move(at + point(px(0.), px(200.)), None, none);
    live_for(SETTLED, cx);
    cx.simulate_mouse_move(at, None, none);
    live_for(TOLD_AFTER, cx);
    let is_told = bounds(cx, ids::LINE_TOLD).is_some();
    assert!(is_told, "the hint came");
    assert!(!draws_the_chat(cx), "and the chat was not drawn for it");
}

#[gpui_kit::test]
fn a_line_at_rest_asks_for_nothing(cx: &mut TestAppContext) {
    let Desk { shell, cx, .. } = desk(cx);
    live_for(SETTLED, cx);
    let woke = watch(&shell, cx);
    live_for(SETTLED, cx);
    assert_eq!((woke.count(), woke.frames()), (0, 0));
}

#[gpui_kit::test]
fn the_edits_of_one_request_stand_beside_the_chat(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    let harbor = Project::new("harbor", &repo.root);
    let mut known = session(&harbor, "Add coupons", AgentStatus::Idle);
    known.project_root.clone_from(&repo.root);
    let kept = Checkpoints::of(&repo.root, &known.id.to_string()).unwrap();
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(known.clone())),
    ];
    let files = ["coupons.txt", "total.txt", "names.txt"];
    let mut requests = Vec::new();
    for file in files {
        let point = kept.take(file).unwrap();
        let asked = spoken(&known, TraceKind::Prompt, format!("Write {file}"));
        let asked = asked.with_timestamps(point.taken_at, Some(point.taken_at));
        requests.push(asked.id);
        events.push(BusEvent::Trace(Arc::new(asked)));
        repo.write(file, file);
        kept.mark(Moment::After).unwrap();
        std::thread::sleep(Duration::from_millis(20));
    }
    feed(&shell, cx, events);
    open_session(&shell, cx, known.id);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    let has_its_point = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(known.id).unwrap();
            let asked = timeline.event(requests[1]).unwrap();
            cockpit.point_before(asked).is_ok()
        })
    };
    wait_until(cx, "the points to be read", has_its_point);

    let at = place(&shell, 1, cx);
    click_on(cx, at);
    let shows = |file: &str, cx: &mut VisualTestContext| {
        frame(cx);
        bounds(cx, ids::commit_file(file)).is_some()
    };
    wait_until(cx, "the edits of the second", |cx| {
        live_for(TOLD_AFTER, cx);
        shows("total.txt", cx)
    });
    assert!(!shows("coupons.txt", cx) && !shows("names.txt", cx));
    assert!(repo.root.join("names.txt").exists(), "no file is touched");

    let back = bounds(cx, ids::EDITS_OF_NOW).unwrap().center();
    click_on(cx, back);
    assert!(bounds(cx, ids::EDITS_OF_A_REQUEST).is_none());
}

#[gpui_kit::test]
fn home_draws_the_line_of_who_works(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.is(|session| session.agent_status = AgentStatus::Working);
    let id = desk.session.id;
    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.update(desk.cx, |cockpit, cx| cockpit.show_home(cx));
    frame(desk.cx);
    for width in [1440., 880.] {
        desk.cx.simulate_resize(size(px(width), px(640.)));
        frame(desk.cx);
        let line = bounds(desk.cx, ids::line_on_home(id)).expect("the line is there");
        assert_eq!(line.size.width, px(136.), "{width}");
    }
}

#[gpui_kit::test]
fn the_row_of_the_steps_stays_where_there_is_no_line(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.is(|session| session.tasks = vec![SessionTask::new("A step")]);
    let row = |desk: &mut Desk<'_>| bounds(desk.cx, ids::TASKS_TOGGLE).is_some();
    assert!(!row(&mut desk), "the line holds the plan");

    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.update(desk.cx, |cockpit, cx| cockpit.show_code(cx));
    frame(desk.cx);
    assert!(row(&mut desk), "beside Code");
    cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.open_session(desk.session.id, cx)
    });
    frame(desk.cx);
    assert!(!row(&mut desk));

    let empty = {
        let mut empty = desk.session.clone();
        empty.id = SessionId::new();
        empty
    };
    let id = empty.id;
    let empty = vec![BusEvent::Session(Arc::new(empty))];
    feed(&desk.shell, desk.cx, empty);
    cockpit.update(desk.cx, |cockpit, cx| cockpit.open_beside(id, cx));
    frame(desk.cx);
    assert!(row(&mut desk), "two chats side by side");

    cockpit.update(desk.cx, |cockpit, cx| cockpit.open_session(id, cx));
    frame(desk.cx);
    assert!(row(&mut desk), "nothing was asked in this chat");
}
