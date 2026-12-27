use std::sync::Arc;

use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::pass;
use crate::support::{
    asked_with_a_rule, feed, frame, next_reply, open, open_session, project, session, trace,
};
use ade_core::{
    AgentStatus, BusEvent, BusSubscription, EventBus, EventId, PermissionDecision, QuestionAnswer,
    TaskSession, TraceEvent, TraceKind, TracePayload, UserReply,
};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point, Role,
    TestAppContext, VisualTestContext, px, size,
};

const ARRIVED: usize = 20;
const AT_REST: usize = 20;
const A_MOMENT: usize = 3;
const UNREAD: usize = 28;
const ANSWERED: usize = 80;

struct Desk<'a> {
    shell: Entity<Shell>,
    replies: BusSubscription,
    waiting: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(calm: bool, cx: &mut TestAppContext) -> Desk<'_> {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    if calm {
        cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    }
    let harbor = project("harbor_app");
    let mut waiting = session(&harbor, "Biometric unlock", AgentStatus::NeedsYou);
    waiting.attention = Some("Asks something".to_owned());
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(waiting.clone())),
    ];
    events.extend((0..30).map(|at| {
        let note = trace(&waiting, TraceKind::Message, &format!("note {at}"));
        BusEvent::Trace(Arc::new(note.finished()))
    }));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, waiting.id);
    pass(ARRIVED + AT_REST, cx);
    Desk {
        shell,
        replies,
        waiting,
        cx,
    }
}

impl Desk<'_> {
    fn tell(&mut self, event: TraceEvent) {
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
        frame(self.cx);
    }

    fn nobody_answered(&mut self) -> bool {
        self.replies.try_recv().is_none()
    }

    fn choice(&mut self, card: EventId) -> Option<usize> {
        self.shell
            .read_with(self.cx, |shell, cx| shell.session().read(cx).choice(card))
    }

    fn middle(&mut self, id: impl Into<ElementId>) -> Point<Pixels> {
        bounds(self.cx, id).unwrap().center()
    }

    fn click(&mut self, position: Point<Pixels>, click_count: usize, first_mouse: bool) {
        self.cx
            .simulate_mouse_move(position, None, Modifiers::default());
        self.cx.simulate_event(MouseDownEvent {
            position,
            click_count,
            first_mouse,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
        });
        self.cx.simulate_event(MouseUpEvent {
            position,
            click_count,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
        });
        frame(self.cx);
    }
}

fn question(of: &TaskSession, request: &str, answer: Option<QuestionAnswer>) -> TraceEvent {
    let text = format!("Which one for {request}?");
    trace(of, TraceKind::Question, &text).with_payload(TracePayload::Question {
        request_id: request.to_owned(),
        question: text.clone(),
        options: ["One", "Two", "Three"].map(str::to_owned).to_vec(),
        several: None,
        answer,
        about: Vec::new(),
        settled: None,
    })
}

fn answered(mut question: TraceEvent, index: usize) -> TraceEvent {
    if let TracePayload::Question { answer, .. } = &mut question.payload {
        *answer = Some(QuestionAnswer::Chosen { index });
    }
    question.finished()
}

fn permission(of: &TaskSession, request: &str, decision: Option<PermissionDecision>) -> TraceEvent {
    trace(of, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
        request_id: request.to_owned(),
        tool: "Bash".to_owned(),
        detail: "npm run build".to_owned(),
        asked: Some(asked_with_a_rule("npm run build")),
        decision,
        settled: None,
    })
}

fn chosen(desk: &mut Desk<'_>) -> (String, usize) {
    match next_reply(&mut desk.replies) {
        UserReply::Question {
            request_id,
            answer: QuestionAnswer::Chosen { index },
            ..
        } => (request_id, index),
        other => panic!("{other:?}"),
    }
}

#[gpui_kit::test]
fn the_click_that_brings_the_window_forward_only_chooses(cx: &mut TestAppContext) {
    let mut desk = desk(false, cx);
    let card = question(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(ARRIVED + AT_REST, desk.cx);

    let second = desk.middle(ids::question_option(id, 1));
    desk.click(second, 1, true);
    assert!(desk.nobody_answered());
    assert_eq!(desk.choice(id), Some(1));
    desk.click(second, 2, false);
    assert!(desk.nobody_answered(), "a double click began outside Usta");

    pass(ANSWERED, desk.cx);
    desk.click(second, 1, false);
    assert_eq!(chosen(&mut desk), ("first".to_owned(), 1));
}

#[gpui_kit::test]
fn the_click_that_brings_the_window_forward_allows_nothing(cx: &mut TestAppContext) {
    let mut desk = desk(false, cx);
    let card = permission(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(ARRIVED + AT_REST, desk.cx);

    for answer in ["allow", "always", "deny"] {
        let at = desk.middle(ids::permission_action(id, answer));
        desk.click(at, 1, true);
        assert!(desk.nobody_answered(), "{answer}");
    }
}

fn a_double_click_answers_one_question_only(calm: bool, cx: &mut TestAppContext) {
    let mut desk = desk(calm, cx);
    let first = question(&desk.waiting, "first", None);
    let second = question(&desk.waiting, "second", None);
    let (one, two) = (first.id, second.id);
    desk.tell(first.clone());
    desk.tell(second);
    pass(ARRIVED + AT_REST, desk.cx);

    for spot in 0..3 {
        let at = desk.middle(ids::question_option(one, spot));
        if spot == 2 {
            desk.click(at, 1, false);
            assert_eq!(chosen(&mut desk), ("first".to_owned(), 2));
            desk.tell(answered(first.clone(), 2));
            for _ in 0..30 {
                desk.click(at, 2, false);
                pass(1, desk.cx);
            }
            assert!(
                desk.nobody_answered(),
                "the second question came under the pointer"
            );
        }
    }
    pass(ANSWERED, desk.cx);
    let at = desk.middle(ids::question_option(two, 0));
    desk.click(at, 1, false);
    assert_eq!(chosen(&mut desk), ("second".to_owned(), 0));
}

#[gpui_kit::test]
fn a_double_click_never_answers_the_question_that_slides_in(cx: &mut TestAppContext) {
    a_double_click_answers_one_question_only(false, cx);
}

#[gpui_kit::test]
fn under_reduced_motion_a_double_click_answers_one_question_too(cx: &mut TestAppContext) {
    a_double_click_answers_one_question_only(true, cx);
}

#[gpui_kit::test]
fn an_option_is_announced_as_what_it_does(cx: &mut TestAppContext) {
    let mut desk = desk(false, cx);
    let card = question(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(ARRIVED + AT_REST, desk.cx);
    desk.cx.update(|window, _| {
        for index in 0..3 {
            let option = window.find(ids::question_option(id, index));
            assert_eq!(option.role(), Some(Role::Button));
        }
    });
}

fn nothing_is_allowed_unread(calm: bool, cx: &mut TestAppContext) {
    let mut desk = desk(calm, cx);
    let first = permission(&desk.waiting, "first", None);
    let old = first.id;
    desk.tell(first);
    pass(ARRIVED + AT_REST, desk.cx);
    let allow = desk.middle(ids::permission_action(old, "allow"));

    let second = permission(&desk.waiting, "second", None);
    let new = second.id;
    desk.tell(second);
    for _ in 0..UNREAD {
        desk.click(allow, 1, false);
        let spot = bounds(desk.cx, ids::permission_action(new, "allow"));
        if let Some(spot) = spot {
            desk.click(spot.center(), 1, false);
        }
        pass(1, desk.cx);
        while let Some(heard) = desk.replies.try_recv() {
            let text = format!("{heard:?}");
            assert!(!text.contains("second"), "allowed before it was read");
        }
    }
}

#[gpui_kit::test]
fn a_request_that_has_just_come_is_not_allowed_by_a_click_on_its_way(cx: &mut TestAppContext) {
    nothing_is_allowed_unread(false, cx);
}

#[gpui_kit::test]
fn under_reduced_motion_a_new_request_waits_for_a_look_too(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    let card = permission(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(A_MOMENT, desk.cx);
    let allow = desk.middle(ids::permission_action(id, "allow"));
    desk.click(allow, 1, false);
    assert!(desk.nobody_answered());
}

#[gpui_kit::test]
fn a_meant_answer_goes_a_third_of_a_second_after_the_card_rests(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    let card = permission(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(AT_REST, desk.cx);
    let allow = desk.middle(ids::permission_action(id, "allow"));
    desk.click(allow, 1, false);
    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Permission {
            decision: PermissionDecision::AllowOnce,
            ..
        }
    ));
}

#[gpui_kit::test]
fn an_impatient_series_of_clicks_on_one_card_is_an_answer(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    let card = permission(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(A_MOMENT, desk.cx);
    let allow = desk.middle(ids::permission_action(id, "allow"));
    desk.click(allow, 1, false);
    assert!(desk.nobody_answered());
    pass(AT_REST, desk.cx);
    desk.click(allow, 2, false);
    assert!(!desk.nobody_answered());
}

#[gpui_kit::test]
fn a_press_held_from_before_the_card_was_ready_is_no_answer(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    let card = permission(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(A_MOMENT, desk.cx);
    let position = desk.middle(ids::permission_action(id, "allow"));
    desk.cx
        .simulate_mouse_down(position, MouseButton::Left, Modifiers::default());
    pass(AT_REST, desk.cx);
    desk.cx
        .simulate_mouse_up(position, MouseButton::Left, Modifiers::default());
    assert!(desk.nobody_answered());
}

#[gpui_kit::test]
fn keys_wait_for_the_card_as_the_pointer_does(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    let card = question(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    press(desk.cx, "cmd-shift-a");
    press(desk.cx, "2");
    assert_eq!(desk.choice(id), None);
    press(desk.cx, "down");
    press(desk.cx, "enter");
    assert_eq!(desk.choice(id), Some(1));
    assert!(desk.nobody_answered());

    pass(AT_REST, desk.cx);
    press(desk.cx, "2");
    assert_eq!(chosen(&mut desk), ("first".to_owned(), 1));
}

#[gpui_kit::test]
fn a_card_that_comes_back_into_sight_is_looked_at_first(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    let card = permission(&desk.waiting, "first", None);
    let id = card.id;
    desk.tell(card);
    pass(ANSWERED, desk.cx);
    desk.cx
        .update(|window, cx| window.click(ids::SIDEBAR_HOME, cx));
    pass(ANSWERED, desk.cx);
    open_session(&desk.shell, desk.cx, desk.waiting.id);
    let allow = desk.middle(ids::permission_action(id, "allow"));
    desk.click(allow, 1, false);
    assert!(desk.nobody_answered());
    pass(AT_REST, desk.cx);
    desk.click(allow, 1, false);
    assert!(!desk.nobody_answered());
}
