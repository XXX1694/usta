use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, BusRecv, EventBus, EventId, PermissionDecision,
    QuestionAnswer, Scene, TaskSession, ToolStatus, TraceEvent, TraceKind, TracePayload, time,
};
use ade_ui::{Shell, ids, stage};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, Pixels, ScrollDelta, Subscription, TestAppContext, VisualTestContext, point,
    px, size,
};
use serde_json::json;

use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{cockpit, command, frame, open_on, trace};

const SIZES: [(f32, f32); 3] = [(1440., 900.), (1000., 700.), (880., 640.)];
const FRAMES: usize = 38;
const UNTIL_THE_ROW_LEFT: usize = 130;
const A_BREATH: Pixels = px(1.);
const MOST_AT_ONCE: f32 = 0.2;
const ASKS_FOR: &str = "npm install left-pad";

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    mark: EventId,
    cx: &'a mut VisualTestContext,
}

fn note(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::Message, "What is left falls into two parts").finished()
}

fn launch(of: &TaskSession, task: &str) -> TraceEvent {
    trace(of, TraceKind::Subagent, task)
        .with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "description": task, "subagent_type": "general-purpose" }),
            output: Some(r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#.to_owned()),
            status: ToolStatus::Completed,
        })
        .finished()
}

fn asks(of: &TaskSession, agent: Option<EventId>, asked: Option<Asked>) -> TraceEvent {
    let is_plan = asked
        .as_ref()
        .is_some_and(|asked| asked.kind == AskedKind::Plan);
    let tool = if is_plan { "ExitPlanMode" } else { "Bash" };
    let event = trace(of, TraceKind::Permission, tool);
    let request_id = format!("permission-{}", event.id);
    let event = event.with_payload(TracePayload::Permission {
        request_id,
        tool: tool.to_owned(),
        detail: ASKS_FOR.to_owned(),
        asked,
        decision: None,
        settled: None,
    });
    match agent {
        Some(agent) => {
            let mut event = event.with_parent(agent);
            event.agent = "general-purpose".to_owned();
            event
        }
        None => event,
    }
}

fn question(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::Question, "Which").with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Which store should keep the receipts?".to_owned(),
        options: vec!["SQLite".to_owned(), "Files".to_owned()],
        several: None,
        answer: None,
        about: Vec::new(),
        settled: None,
    })
}

fn with_an_answer(asked: &TraceEvent, with: PermissionDecision) -> TraceEvent {
    let mut answered = asked.clone();
    match &mut answered.payload {
        TracePayload::Permission { decision, .. } => *decision = Some(with),
        TracePayload::Question { answer, .. } => {
            *answer = Some(QuestionAnswer::Chosen { index: 0 });
        }
        other => panic!("{other:?}"),
    }
    answered.finished()
}

impl Desk<'_> {
    fn tell(&mut self, events: Vec<TraceEvent>, status: AgentStatus) {
        self.session.agent_status = status;
        self.session.touch();
        let now = BusEvent::Session(Arc::new(self.session.clone()));
        let events = events.into_iter().map(Arc::new).map(BusEvent::Trace);
        let told = events.chain([now]).map(BusRecv::Event).collect();
        cockpit(&self.shell, self.cx).update(self.cx, |cockpit, cx| cockpit.receive(told, cx));
    }

    fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        bounds(self.cx, id).is_some()
    }

    fn top(&mut self) -> Pixels {
        let mark = ids::timeline_event(self.mark);
        bounds(self.cx, mark).expect("the text is in sight").top()
    }

    fn watched(&mut self) -> (Rc<RefCell<Vec<Pixels>>>, Subscription) {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let (tops, view, mark) = (Rc::clone(&seen), self.shell.clone(), self.mark);
        let watch = self.cx.update(|window, cx| {
            let session = view.read(cx).session().clone();
            window.observe(&session, cx, move |_, window, _| {
                let drawn = window.try_find(ids::timeline_event(mark));
                let top = drawn.map(|drawn| drawn.bounds().top());
                tops.borrow_mut().extend(top);
            })
        });
        (seen, watch)
    }

    fn stands_still(&mut self, told: Vec<TraceEvent>, status: AgentStatus, what: &str) {
        self.stands_still_for(FRAMES, told, status, what);
    }

    fn stands_still_for(
        &mut self,
        frames: usize,
        told: Vec<TraceEvent>,
        status: AgentStatus,
        what: &str,
    ) {
        let before = self.top();
        let (seen, _watch) = self.watched();
        self.tell(told, status);
        for _ in 0..frames {
            let top = self.top();
            seen.borrow_mut().push(top);
            pass(1, self.cx);
        }
        let tops = seen.borrow();
        let moved = tops.iter().any(|top| (*top - before).abs() > A_BREATH);
        assert!(!moved, "{what}: it stood at {before:?} and went {tops:?}");
    }
}

fn desk<'a>(
    cx: &'a mut TestAppContext,
    (width, height): (f32, f32),
    scene: Scene,
    tell: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
) -> Desk<'a> {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(width), px(height)));
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(scene, &shell, toolbox, &bus, cx);
    });
    frame(cx);
    let asks = cockpit(&shell, cx).read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.selected_session().unwrap())
    });
    let said = note(&asks);
    let mut desk = Desk {
        shell,
        mark: said.id,
        cx,
        session: asks,
    };
    let told = [said].into_iter().chain(tell(&desk.session)).collect();
    desk.tell(told, AgentStatus::NeedsYou);
    let_cards_rest(desk.cx);
    let_cards_rest(desk.cx);
    assert!(!desk.shows(ids::COMPOSER_SEND), "a card is open");
    desk
}

fn of_a_subagent(session: &TaskSession, asked: &mut Option<TraceEvent>) -> Vec<TraceEvent> {
    let sent = launch(session, "Create the slug module");
    let request = asks(session, Some(sent.id), None);
    *asked = Some(request.clone());
    vec![sent, request]
}

#[gpui_kit::test]
fn an_answer_to_a_subagent_does_not_move_the_text(cx: &mut TestAppContext) {
    for window in SIZES {
        for scene in [Scene::Team, Scene::Chat] {
            for decision in [
                PermissionDecision::AllowOnce,
                PermissionDecision::AllowAlways,
                PermissionDecision::Deny,
            ] {
                let mut asked = None;
                let mut desk = desk(cx, window, scene, |of| of_a_subagent(of, &mut asked));
                let answered = with_an_answer(&asked.unwrap(), decision);
                let what = format!("{decision:?} in {scene:?} at {window:?}");
                desk.stands_still(vec![answered], AgentStatus::Working, &what);
            }
        }
    }
}

#[gpui_kit::test]
fn an_answer_to_the_main_agent_does_not_move_the_text(cx: &mut TestAppContext) {
    for window in SIZES {
        for scene in [Scene::Team, Scene::Chat] {
            let mut asked = None;
            let mut desk = desk(cx, window, scene, |of| {
                let request = asks(of, None, None);
                asked = Some(request.clone());
                vec![request]
            });
            let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
            let runs = command(&desk.session, ASKS_FOR);
            let what = format!("the main agent in {scene:?} at {window:?}");
            desk.stands_still(vec![answered, runs], AgentStatus::Working, &what);
        }
    }
}

#[gpui_kit::test]
fn an_answered_question_does_not_move_the_text(cx: &mut TestAppContext) {
    for window in SIZES {
        let mut asked = None;
        let mut desk = desk(cx, window, Scene::Chat, |of| {
            let request = question(of);
            asked = Some(request.clone());
            vec![request]
        });
        let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
        let what = format!("a question at {window:?}");
        desk.stands_still(vec![answered], AgentStatus::Working, &what);
    }
}

#[gpui_kit::test]
fn an_approved_plan_does_not_move_the_text(cx: &mut TestAppContext) {
    for window in SIZES {
        let mut asked = None;
        let mut desk = desk(cx, window, Scene::Chat, |of| {
            let plan = Asked::new(AskedKind::Plan, "## Plan\n\n1. Read\n2. Write\n3. Check\n");
            let request = asks(of, None, Some(plan));
            asked = Some(request.clone());
            vec![request]
        });
        let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
        let what = format!("a plan at {window:?}");
        desk.stands_still(vec![answered], AgentStatus::Working, &what);
    }
}

#[gpui_kit::test]
fn two_answers_in_a_row_do_not_move_the_text(cx: &mut TestAppContext) {
    for window in SIZES {
        let mut both = Vec::new();
        let mut desk = desk(cx, window, Scene::Chat, |of| {
            let crew = [launch(of, "Create the slug module"), launch(of, "Test it")];
            both.extend(crew.iter().map(|sent| asks(of, Some(sent.id), None)));
            crew.into_iter().chain([both[0].clone()]).collect()
        });
        let first = with_an_answer(&both[0], PermissionDecision::AllowOnce);
        let next = vec![first, both[1].clone()];
        let what = format!("one more asks at {window:?}");
        desk.stands_still(next, AgentStatus::NeedsYou, &what);
        let_cards_rest(desk.cx);
        let last = with_an_answer(&both[1], PermissionDecision::AllowOnce);
        let what = format!("the second answer at {window:?}");
        desk.stands_still(vec![last], AgentStatus::Working, &what);
    }
}

#[gpui_kit::test]
fn a_card_and_the_text_above_it_move_as_one(cx: &mut TestAppContext) {
    for window in SIZES {
        let mut both = Vec::new();
        let mut desk = desk(cx, window, Scene::Chat, |of| {
            let sent = launch(of, "Create the slug module");
            both.extend([(); 2].map(|()| asks(of, Some(sent.id), None)));
            vec![sent, both[0].clone()]
        });
        let first = with_an_answer(&both[0], PermissionDecision::AllowOnce);
        desk.tell(vec![first], AgentStatus::Working);
        pass(2 * UNTIL_THE_ROW_LEFT, desk.cx);

        let before = desk.top();
        let (seen, _watch) = desk.watched();
        desk.tell(vec![both[1].clone()], AgentStatus::NeedsYou);
        for _ in 0..FRAMES {
            let mark = bounds(desk.cx, ids::timeline_event(desk.mark));
            seen.borrow_mut().extend(mark.map(|mark| mark.top()));
            pass(1, desk.cx);
        }
        let tops = [vec![before], seen.take()].concat();
        let steps: Vec<f32> = tops
            .windows(2)
            .map(|pair| f32::from(pair[0] - pair[1]))
            .collect();
        let whole: f32 = steps.iter().sum();
        let most = steps.iter().copied().fold(0., f32::max);
        assert!(steps.iter().all(|step| *step > -1.), "{window:?} {steps:?}");
        assert!(
            most <= (whole * MOST_AT_ONCE).max(2.),
            "{window:?}: {most} of {whole} at once, {steps:?}"
        );
    }
}

#[gpui_kit::test]
fn the_end_is_followed_again_after_an_answer(cx: &mut TestAppContext) {
    let mut asked = None;
    let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
        of_a_subagent(of, &mut asked)
    });
    let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
    desk.tell(vec![answered], AgentStatus::Working);
    for _ in 0..FRAMES {
        assert!(!desk.shows(ids::JUMP_TO_LATEST), "nobody has scrolled");
        pass(1, desk.cx);
    }
    let more: Vec<TraceEvent> = (0..40).map(|_| note(&desk.session)).collect();
    let last = more.last().unwrap().id;
    desk.tell(more, AgentStatus::Working);
    pass(FRAMES, desk.cx);
    assert!(desk.shows(ids::timeline_event(last)));
    assert!(!desk.shows(ids::JUMP_TO_LATEST));
}

#[gpui_kit::test]
fn after_a_refusal_nothing_leads_to_a_last_line_that_is_in_sight(cx: &mut TestAppContext) {
    for window in [(1440., 900.), (880., 684.)] {
        let mut asked = None;
        let mut desk = desk(cx, window, Scene::Chat, |of| {
            let request = asks(of, None, None);
            asked = Some(request.clone());
            vec![request]
        });
        let denied = with_an_answer(&asked.unwrap(), PermissionDecision::Deny);
        let last = note(&desk.session);
        let id = last.id;
        desk.tell(vec![denied, last], AgentStatus::Working);
        for frame in 0..UNTIL_THE_ROW_LEFT {
            pass(1, desk.cx);
            let what = format!("{window:?}, frame {frame}");
            assert!(!desk.shows(ids::JUMP_TO_LATEST), "{what}");
        }
        assert!(desk.shows(ids::timeline_event(id)), "{window:?}");
        let up = ScrollDelta::Pixels(point(px(0.), px(400.)));
        desk.cx
            .update(|window, cx| window.scroll(ids::SESSION_TIMELINE, up, cx));
        pass(FRAMES, desk.cx);
        assert!(
            desk.shows(ids::JUMP_TO_LATEST),
            "{window:?}: read further up"
        );
    }
}

#[gpui_kit::test]
fn an_answer_with_reduced_motion_does_not_move_the_text(cx: &mut TestAppContext) {
    for window in SIZES {
        let mut asked = None;
        let mut desk = desk(cx, window, Scene::Chat, |of| of_a_subagent(of, &mut asked));
        desk.cx.update(|_, cx| cx.set_reduce_motion(true));
        let_cards_rest(desk.cx);
        let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
        let what = format!("without motion at {window:?}");
        let told = vec![answered];
        desk.stands_still_for(UNTIL_THE_ROW_LEFT, told, AgentStatus::Working, &what);
    }
}

#[gpui_kit::test]
fn an_answer_does_not_move_whoever_reads_further_up(cx: &mut TestAppContext) {
    let mut asked = None;
    let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
        of_a_subagent(of, &mut asked)
    });
    let up = ScrollDelta::Pixels(point(px(0.), px(120.)));
    desk.cx
        .update(|window, cx| window.scroll(ids::SESSION_TIMELINE, up, cx));
    pass(FRAMES, desk.cx);
    assert!(desk.shows(ids::JUMP_TO_LATEST));
    let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
    let what = "read further up";
    desk.stands_still_for(
        UNTIL_THE_ROW_LEFT,
        vec![answered],
        AgentStatus::Working,
        what,
    );
}

#[gpui_kit::test]
fn an_allowed_command_stands_under_its_agent_for_a_moment(cx: &mut TestAppContext) {
    for window in SIZES {
        let mut asked = None;
        let mut desk = desk(cx, window, Scene::Chat, |of| of_a_subagent(of, &mut asked));
        let asked = asked.unwrap();
        let answered = with_an_answer(&asked, PermissionDecision::AllowOnce);
        desk.tell(vec![answered], AgentStatus::Working);
        pass(FRAMES, desk.cx);
        assert!(desk.shows(ids::allowed_command(asked.id)), "{window:?}");
        assert!(!desk.shows(ids::permission_card(asked.id)));
        pass(UNTIL_THE_ROW_LEFT, desk.cx);
        assert!(!desk.shows(ids::allowed_command(asked.id)), "{window:?}");
        assert!(!desk.shows(ids::JUMP_TO_LATEST), "the end is followed");
    }
    let mut asked = None;
    let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
        of_a_subagent(of, &mut asked)
    });
    let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
    desk.stands_still_for(
        UNTIL_THE_ROW_LEFT,
        vec![answered],
        AgentStatus::Working,
        "until the row has left",
    );
}

#[gpui_kit::test]
fn a_refusal_stays_in_the_feed(cx: &mut TestAppContext) {
    for with_words in [false, true] {
        let mut asked = None;
        let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
            of_a_subagent(of, &mut asked)
        });
        let asked = asked.unwrap();
        let mut batch = vec![with_an_answer(&asked, PermissionDecision::Deny)];
        batch.extend(with_words.then(|| note(&desk.session)));
        desk.tell(batch, AgentStatus::Working);
        for _ in 0..2 {
            pass(UNTIL_THE_ROW_LEFT, desk.cx);
            assert!(desk.shows(ids::decided(asked.id)), "words: {with_words}");
        }
    }
}

#[gpui_kit::test]
fn words_under_an_answer_stand_still_once_they_are_there(cx: &mut TestAppContext) {
    for decision in [PermissionDecision::AllowOnce, PermissionDecision::Deny] {
        let mut asked = None;
        let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
            of_a_subagent(of, &mut asked)
        });
        let asked = asked.unwrap();
        desk.tell(vec![with_an_answer(&asked, decision)], AgentStatus::Working);
        pass(FRAMES, desk.cx);
        let said = note(&desk.session);
        let words = ids::timeline_event(said.id);
        desk.tell(vec![said], AgentStatus::Working);
        pass(1, desk.cx);
        let top = |desk: &mut Desk<'_>| bounds(desk.cx, words.clone()).map(|words| words.top());
        let first = top(&mut desk);
        assert!(first.is_some());
        for frame in 0..2 * UNTIL_THE_ROW_LEFT {
            pass(1, desk.cx);
            assert_eq!(top(&mut desk), first, "{decision:?}, frame {frame}");
        }
        let row = match decision {
            PermissionDecision::Deny => ids::decided(asked.id),
            _ => ids::allowed_command(asked.id),
        };
        assert!(desk.shows(row), "what they are about stays");
    }
}

#[gpui_kit::test]
fn when_another_card_waits_the_answer_is_told_by_the_card_that_folds(cx: &mut TestAppContext) {
    let mut both = Vec::new();
    let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
        let sent = launch(of, "Create the slug module");
        both.extend([(); 2].map(|()| asks(of, Some(sent.id), None)));
        vec![sent, both[0].clone()]
    });
    let told = ids::decided_now(both[0].id);
    let first = with_an_answer(&both[0], PermissionDecision::AllowOnce);
    desk.tell(vec![first, both[1].clone()], AgentStatus::NeedsYou);
    pass(6, desk.cx);
    let word = desk.cx.update(|window, _| {
        let word = window.find(told.clone());
        word.label().unwrap_or_default().to_owned()
    });
    assert_eq!(word, "Allowed");
    assert!(!desk.shows(ids::allowed_command(both[0].id)));
    pass(FRAMES, desk.cx);
    assert!(!desk.shows(told));
}

#[gpui_kit::test]
fn words_that_come_with_the_answer_do_not_move_the_text(cx: &mut TestAppContext) {
    for window in SIZES {
        let mut asked = None;
        let mut desk = desk(cx, window, Scene::Chat, |of| of_a_subagent(of, &mut asked));
        let answered = with_an_answer(&asked.unwrap(), PermissionDecision::Deny);
        let said = note(&desk.session);
        let what = format!("a refusal with words at {window:?}");
        let told = vec![answered, said];
        desk.stands_still_for(UNTIL_THE_ROW_LEFT, told, AgentStatus::Working, &what);
    }
}

#[gpui_kit::test]
fn under_an_open_card_the_line_says_who_waits(cx: &mut TestAppContext) {
    for (window, is_said) in SIZES.into_iter().zip([true, true, false]) {
        let mut asked = None;
        let mut desk = desk(cx, window, Scene::Chat, |of| of_a_subagent(of, &mut asked));
        assert_eq!(desk.shows(ids::SESSION_WAITS), is_said, "{window:?}");
        let answered = with_an_answer(&asked.unwrap(), PermissionDecision::AllowOnce);
        desk.tell(vec![answered], AgentStatus::Working);
        assert!(!desk.shows(ids::SESSION_WAITS));
        assert!(desk.shows(ids::SESSION_THINKING));
    }
}

#[gpui_kit::test]
fn whoever_scrolls_while_the_card_folds_is_not_brought_back(cx: &mut TestAppContext) {
    let mut asked = None;
    let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
        of_a_subagent(of, &mut asked)
    });
    let answered = with_an_answer(&asked.unwrap(), PermissionDecision::Deny);
    let denied = ids::permission_card(answered.id);
    desk.tell(vec![answered], AgentStatus::Working);
    pass(4, desk.cx);
    let up = ScrollDelta::Pixels(point(px(0.), px(150.)));
    desk.cx
        .update(|window, cx| window.scroll(ids::SESSION_TIMELINE, up, cx));
    pass(1, desk.cx);
    let there = desk.top();
    pass(FRAMES, desk.cx);
    assert_eq!(desk.top(), there);
    assert!(desk.shows(denied), "the last line is in sight");
    assert!(!desk.shows(ids::JUMP_TO_LATEST));
    let more = (0..40).map(|_| note(&desk.session)).collect();
    desk.tell(more, AgentStatus::Working);
    pass(FRAMES, desk.cx);
    assert_eq!(desk.top(), there, "the reader stays");
    assert!(desk.shows(ids::JUMP_TO_LATEST), "and there is more below");
}

#[gpui_kit::test]
fn a_card_that_comes_after_an_answer_does_not_slide_from_under_the_hand(cx: &mut TestAppContext) {
    let mut both = Vec::new();
    let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
        let sent = launch(of, "Create the slug module");
        both.extend([(); 2].map(|()| asks(of, Some(sent.id), None)));
        vec![sent, both[0].clone()]
    });
    let first = with_an_answer(&both[0], PermissionDecision::AllowOnce);
    desk.tell(vec![first], AgentStatus::Working);
    pass(FRAMES, desk.cx);
    let row = ids::allowed_command(both[0].id);
    assert!(desk.shows(row.clone()));
    desk.tell(vec![both[1].clone()], AgentStatus::NeedsYou);
    assert!(!desk.shows(row), "the card needs the room");
    pass(FRAMES, desk.cx);
    let card = ids::permission_action(both[1].id, "allow");
    let top = |desk: &mut Desk<'_>| bounds(desk.cx, card.clone()).unwrap().top();
    let stands = top(&mut desk);
    for frame in 0..UNTIL_THE_ROW_LEFT {
        pass(1, desk.cx);
        assert_eq!(top(&mut desk), stands, "frame {frame}");
    }
}

#[gpui_kit::test]
fn words_between_an_answer_and_the_next_card_stand_still(cx: &mut TestAppContext) {
    let mut both = Vec::new();
    let mut desk = desk(cx, SIZES[0], Scene::Chat, |of| {
        let sent = launch(of, "Create the slug module");
        both.extend([(); 2].map(|()| asks(of, Some(sent.id), None)));
        vec![sent, both[0].clone()]
    });
    let first = with_an_answer(&both[0], PermissionDecision::AllowOnce);
    desk.tell(vec![first], AgentStatus::Working);
    pass(FRAMES, desk.cx);
    let said = note(&desk.session);
    let words = ids::timeline_event(said.id);
    desk.tell(vec![said], AgentStatus::Working);
    pass(FRAMES / 2, desk.cx);
    let row = ids::allowed_command(both[0].id);
    let gap = |desk: &mut Desk<'_>| {
        let row = bounds(desk.cx, row.clone()).expect("the row stays");
        bounds(desk.cx, words.clone()).unwrap().top() - row.bottom()
    };
    let stands = gap(&mut desk);
    desk.tell(vec![both[1].clone()], AgentStatus::NeedsYou);
    for frame in 0..2 * UNTIL_THE_ROW_LEFT {
        assert_eq!(gap(&mut desk), stands, "frame {frame}");
        pass(1, desk.cx);
    }
}
