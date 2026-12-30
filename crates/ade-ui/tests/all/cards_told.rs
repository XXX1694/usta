use std::sync::Arc;

use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, nudge, pass};
use crate::support::{command, feed, frame, open, open_session, project, session, trace, world};
use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, EventBus, EventId, PermissionDecision, TaskSession,
    TraceEvent, TraceKind, TracePayload,
};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

const PARSED_LATE: usize = 40;
const TASK: &str = "Walk through every screen of the sign-in flow and compare it with the design";
const HIDDEN: &str = "publish \u{202E}hs.lla-eteled";
const SPELLED: &str = "publish ⟨U+202E⟩hs.lla-eteled";

fn waiting(
    cx: &mut TestAppContext,
    tell: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
) -> (Entity<Shell>, TaskSession, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut asks = session(&harbor, "Biometric unlock", AgentStatus::NeedsYou);
    asks.attention = Some("Asks something".to_owned());
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(asks.clone())),
    ];
    let told = tell(&asks).into_iter();
    events.extend(told.map(|event| BusEvent::Trace(Arc::new(event))));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, asks.id);
    let_cards_rest(cx);
    (shell, asks, cx)
}

fn permission(
    of: &TaskSession,
    asked: Option<Asked>,
    decision: Option<PermissionDecision>,
) -> TraceEvent {
    let plan = asked
        .as_ref()
        .is_some_and(|asked| asked.kind == AskedKind::Plan);
    let tool = if plan { "ExitPlanMode" } else { "Bash" };
    trace(of, TraceKind::Permission, tool).with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: tool.to_owned(),
        detail: "rm -r build".to_owned(),
        asked,
        decision,
        settled: None,
    })
}

fn label(cx: &mut VisualTestContext, id: impl Into<gpui_kit::ElementId>) -> String {
    let id = id.into();
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn a_card_says_which_subagent_asks_at_every_width(cx: &mut TestAppContext) {
    let mut card = None;
    let (_, _, cx) = waiting(cx, |of| {
        let launch = trace(of, TraceKind::Subagent, TASK);
        let mut ask = permission(of, None, None).with_parent(launch.id);
        ask.agent = "ui-designer".to_owned();
        card = Some(ask.id);
        vec![launch, ask]
    });
    let card = card.unwrap();
    for (width, height) in [(1440., 900.), (1000., 700.), (880., 640.)] {
        cx.simulate_resize(size(px(width), px(height)));
        let_cards_rest(cx);
        let told = label(cx, ids::permission_card(card));
        assert!(told.contains("ui-designer"), "{told:?} at {width}");
        assert!(told.contains(TASK), "{told:?} at {width}");
        let sign = bounds(cx, ids::emblem(card)).expect("the sign of the role is there");
        let slip = bounds(cx, ids::permission_card(card)).unwrap();
        assert!(sign.right() <= slip.left() + px(24.), "at {width}");
    }
}

fn long_plan() -> String {
    let step = "Move one more screen to the new tokens and measure it again.\n\n";
    format!("## A long plan\n\n{}", step.repeat(120))
}

#[gpui_kit::test]
fn a_long_plan_is_drawn_before_it_can_be_approved(cx: &mut TestAppContext) {
    let text = long_plan();
    assert!(text.len() > 4_096);
    let bus = EventBus::new(64);
    let mut replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    let (_, running, _, mut events) = world();
    let plan = permission(&running, Some(Asked::new(AskedKind::Plan, &text)), None);
    let card = plan.id;
    events.push(BusEvent::Trace(Arc::new(plan)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let approve = ids::permission_action(card, "allow");
    let height = |cx: &mut VisualTestContext| {
        bounds(cx, ids::permission_body(card)).map_or(px(0.), |body| body.size.height)
    };
    let mut told = None;
    for _ in 0..PARSED_LATE {
        nudge(cx);
        let drawn = height(cx);
        cx.update(|window, cx| window.click(approve.clone(), cx));
        if told.is_none() && replies.try_recv().is_some() {
            told = Some(drawn);
        }
    }
    let drawn = told.expect("a drawn plan can be approved");
    assert!(drawn > px(200.), "approved while {drawn:?} of it was drawn");
}

fn answered(decision: PermissionDecision, cx: &mut TestAppContext) -> String {
    let mut id = None;
    let (_, _, cx) = waiting(cx, |of| {
        let card = permission(of, None, Some(decision)).finished();
        id = Some(card.id);
        vec![card]
    });
    let word = bounds(cx, ids::decided(id.unwrap())).expect("the decision is drawn");
    assert!(word.size.width > px(20.));
    label(cx, ids::decided(id.unwrap()))
}

#[gpui_kit::test]
fn a_card_allowed_once_says_so(cx: &mut TestAppContext) {
    assert_eq!(answered(PermissionDecision::AllowOnce, cx), "Allowed");
}

#[gpui_kit::test]
fn a_card_allowed_for_good_says_so(cx: &mut TestAppContext) {
    assert_eq!(
        answered(PermissionDecision::AllowAlways, cx),
        "Always allowed"
    );
}

#[gpui_kit::test]
fn a_refused_card_says_so(cx: &mut TestAppContext) {
    assert_eq!(answered(PermissionDecision::Deny, cx), "Denied");
}

#[gpui_kit::test]
fn an_allowed_command_stands_once_in_the_chat(cx: &mut TestAppContext) {
    let mut ids = Vec::new();
    let (_, _, cx) = waiting(cx, |of| {
        let call = command(of, "rm -r build");
        let card = permission(of, None, Some(PermissionDecision::AllowOnce)).finished();
        let other = command(of, "ls");
        let refused = permission(of, None, Some(PermissionDecision::Deny)).finished();
        ids = vec![card.id, refused.id];
        vec![call, card, other, refused]
    });
    assert!(
        bounds(cx, ids::decided(ids[0])).is_none(),
        "its call says it"
    );
    assert!(bounds(cx, ids::decided(ids[1])).is_some());
}

#[gpui_kit::test]
fn a_question_spells_out_what_hides_in_it(cx: &mut TestAppContext) {
    let mut id = None;
    let (_, _, cx) = waiting(cx, |of| {
        let ask = trace(of, TraceKind::Question, "Which").with_payload(TracePayload::Question {
            request_id: "question-1".to_owned(),
            question: format!("Run {HIDDEN}?"),
            options: vec![HIDDEN.to_owned(), "No".to_owned()],
            several: None,
            answer: None,
            about: Vec::new(),
            settled: None,
        });
        id = Some(ask.id);
        vec![ask]
    });
    let id: EventId = id.unwrap();
    pass(1, cx);
    assert_eq!(label(cx, ids::question_option(id, 0)), SPELLED);
    assert_eq!(label(cx, ids::question_card(id)), format!("Run {SPELLED}?"));
    frame(cx);
}
