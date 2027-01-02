use std::sync::Arc;

use ade_core::strangers::Strangers;
use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, BusSubscription, EventBus, EventId,
    PermissionDecision, PermissionMode, TaskSession, TextSize, TraceEvent, TraceKind, TracePayload,
    UserReply,
};
use ade_ui::{Shell, ids, text_size};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::let_cards_rest;
use crate::support::{agent_says, cockpit, feed, next_reply, open, open_session, project, session};
use crate::support::{frame, trace};

const AUTO: &str = "auto";
const TESTS: &str = "cargo test";
const DELETES: &str = "rm -rf fixtures/old";

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    replies: BusSubscription,
    card: EventId,
    cx: &'a mut VisualTestContext,
}

fn command(text: &str) -> Asked {
    let mut asked = Asked::new(AskedKind::Command, text);
    asked.always = vec!["allows it without asking in this project".to_owned()];
    asked
}

fn request(of: &TaskSession, tool: &str, asked: Asked) -> TraceEvent {
    let detail = asked.text.clone();
    trace(of, TraceKind::Permission, tool).with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: tool.to_owned(),
        detail,
        asked: Some(asked),
        decision: None,
        settled: None,
    })
}

fn desk<'a>(
    mode: PermissionMode,
    (tool, asked): (&str, Asked),
    cx: &'a mut TestAppContext,
) -> Desk<'a> {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut session = session(&harbor, "Receipts", AgentStatus::NeedsYou);
    session.permission_mode = mode;
    session.attention = Some("Asks something".to_owned());
    let card = request(&session, tool, asked);
    let id = card.id;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(session.clone())),
        BusEvent::Trace(Arc::new(card)),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, session.id);
    let_cards_rest(cx);
    Desk {
        shell,
        session,
        replies,
        card: id,
        cx,
    }
}

impl Desk<'_> {
    fn offers(&mut self) -> bool {
        bounds(self.cx, ids::permission_action(self.card, AUTO)).is_some()
    }

    fn switched(&self) -> UserReply {
        UserReply::Permission {
            session_id: self.session.id,
            request_id: "permission-1".to_owned(),
            decision: PermissionDecision::AllowInAuto,
            reason: None,
        }
    }
}

#[gpui_kit::test]
fn the_word_is_there_only_where_auto_is_a_step_forward(cx: &mut TestAppContext) {
    for (mode, is_there) in [
        (PermissionMode::Default, true),
        (PermissionMode::AcceptEdits, true),
        (PermissionMode::Plan, false),
        (PermissionMode::Auto, false),
    ] {
        let mut desk = desk(mode, ("Bash", command(TESTS)), cx);
        assert_eq!(desk.offers(), is_there, "{mode:?}");
    }
}

#[gpui_kit::test]
fn a_plan_and_what_cannot_be_undone_do_not_offer_it(cx: &mut TestAppContext) {
    let plan = Asked::new(AskedKind::Plan, "## Add unlock\n\n1. Add a port");
    let mut moved = command(TESTS);
    moved.in_terminal = true;
    for (tool, asked) in [
        ("ExitPlanMode", plan),
        ("Bash", command(DELETES)),
        ("Bash", moved),
    ] {
        let what = asked.text.clone();
        let mut desk = desk(PermissionMode::Default, (tool, asked), cx);
        assert!(!desk.offers(), "{what}");
    }
}

#[gpui_kit::test]
fn the_card_of_a_helper_offers_it_too(cx: &mut TestAppContext) {
    let mut desk = desk(PermissionMode::Default, ("Bash", command(TESTS)), cx);
    let launch = trace(&desk.session, TraceKind::Subagent, "Check the parts");
    let mut asks = request(&desk.session, "Bash", command("cargo clippy"));
    asks.parent_id = Some(launch.id);
    asks.agent_id = Some("a21c402364f9572b8".to_owned());
    desk.card = asks.id;
    let events = [launch, asks].map(|event| BusEvent::Trace(Arc::new(event)));
    feed(&desk.shell, desk.cx, events.into());
    let_cards_rest(desk.cx);
    assert!(desk.offers(), "the mode belongs to the whole session");
}

#[gpui_kit::test]
fn two_clicks_allow_once_and_the_row_says_what_comes(cx: &mut TestAppContext) {
    let mut desk = desk(PermissionMode::Default, ("Bash", command(TESTS)), cx);
    let auto = ids::permission_action(desk.card, AUTO);
    desk.cx.update(|window, cx| {
        window.click(auto.clone(), cx);
        if window.try_find(auto.clone()).is_some() {
            window.click(auto, cx);
        }
    });
    frame(desk.cx);
    assert_eq!(next_reply(&mut desk.replies), desk.switched());
    assert!(desk.replies.try_recv().is_none(), "answered once");

    let mut decided = request(&desk.session, "Bash", command(TESTS)).finished();
    decided.id = desk.card;
    if let TracePayload::Permission { decision, .. } = &mut decided.payload {
        *decision = Some(PermissionDecision::AllowInAuto);
    }
    feed(
        &desk.shell,
        desk.cx,
        vec![BusEvent::Trace(Arc::new(decided))],
    );
    let_cards_rest(desk.cx);
    let card = ids::decided(desk.card);
    let row = desk
        .cx
        .update(|window, _| window.find(card).label().map(str::to_owned));
    assert_eq!(row.as_deref(), Some("Allowed, Auto from here"));
}

#[gpui_kit::test]
fn the_keyboard_reaches_it_last(cx: &mut TestAppContext) {
    let mut desk = desk(PermissionMode::Default, ("Bash", command(TESTS)), cx);
    press(desk.cx, "cmd-shift-a");
    let_cards_rest(desk.cx);
    let auto = ids::permission_action(desk.card, AUTO);
    for _ in 0..12 {
        let is_on = desk
            .cx
            .update(|window, _| window.find(auto.clone()).focused() == Some(true));
        if is_on {
            press(desk.cx, "enter");
            assert_eq!(next_reply(&mut desk.replies), desk.switched());
            return;
        }
        press(desk.cx, "tab");
    }
    panic!("Tab never comes to it");
}

#[gpui_kit::test]
fn an_account_without_auto_is_asked_only_once(cx: &mut TestAppContext) {
    let mut desk = desk(PermissionMode::Default, ("Bash", command(TESTS)), cx);
    let auto = ids::permission_action(desk.card, AUTO);
    desk.cx.update(|window, cx| window.click(auto, cx));
    frame(desk.cx);
    let id = desk.session.id;
    let offers = |desk: &mut Desk<'_>| {
        cockpit(&desk.shell, desk.cx).read_with(desk.cx, |cockpit, _| cockpit.offers_auto(id))
    };
    assert!(offers(&mut desk));
    agent_says(&desk.shell, desk.cx, id, PermissionMode::Default);
    assert!(!offers(&mut desk), "Claude Code stayed where it was");
    agent_says(&desk.shell, desk.cx, id, PermissionMode::Auto);
    agent_says(&desk.shell, desk.cx, id, PermissionMode::Default);
    assert!(
        offers(&mut desk),
        "and an Auto that was seen is known again"
    );
}

#[gpui_kit::test]
fn beside_the_text_of_others_auto_is_offered_once_it_is_trusted(cx: &mut TestAppContext) {
    let mut desk = desk(PermissionMode::Default, ("Bash", command(TESTS)), cx);
    let auto = ids::permission_action(desk.card, AUTO);
    let is_offered = |desk: &mut Desk<'_>| {
        let auto = auto.clone();
        desk.cx.update(|window, _| window.try_find(auto).is_some())
    };
    assert!(is_offered(&mut desk));
    let mut devon = Strangers::person("devon");
    for is_trusted in [false, true] {
        if is_trusted {
            devon.trust();
        }
        desk.session.strangers = Some(devon.clone());
        desk.session.touch();
        let news = BusEvent::Session(Arc::new(desk.session.clone()));
        feed(&desk.shell, desk.cx, vec![news]);
        let_cards_rest(desk.cx);
        assert_eq!(is_offered(&mut desk), is_trusted);
    }
}

const LONG: &str = "flutter pub add image_cropper image_picker flutter_image_compress --hosted-url";

#[gpui_kit::test]
fn a_long_rule_stays_inside_the_card_with_every_word(cx: &mut TestAppContext) {
    let mut asked = command(LONG);
    asked.lasting = Some(format!("\"{LONG} …\" in this project"));
    let desk = desk(PermissionMode::Default, ("Bash", asked), cx);
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        desk.cx.update(|window, cx| {
            text_size::follow(TextSize::nearest(130), cx);
            window.refresh();
        });
        desk.cx.simulate_resize(size(px(880.), px(684.)));
        for _ in 0..6 {
            frame(desk.cx);
        }
        let [card, always, allow] = [
            ids::permission_card(desk.card),
            ids::permission_action(desk.card, "always"),
            ids::permission_action(desk.card, "allow"),
        ]
        .map(|id| bounds(desk.cx, id).expect("it is drawn"));
        assert!(
            always.right() <= card.right() - INSIDE + px(6.),
            "{tongue:?}"
        );
        assert!(
            always.size.height > allow.size.height,
            "{tongue:?}: it wraps"
        );
        assert!(always.bottom() <= card.bottom(), "{tongue:?}");
    }
    desk.cx
        .update(|_, cx| text_size::follow(TextSize::default(), cx));
}

const INSIDE: Pixels = px(16.);
const BETWEEN: Pixels = px(4.);

#[gpui_kit::test]
fn what_widens_the_permission_stands_together(cx: &mut TestAppContext) {
    let desk = desk(PermissionMode::Default, ("Bash", command(TESTS)), cx);
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        desk.cx.update(|window, _| window.refresh());
        for (wide, high) in [(880., 684.), (1_440., 900.)] {
            desk.cx.simulate_resize(size(px(wide), px(high)));
            for _ in 0..4 {
                frame(desk.cx);
            }
            let card = desk.card;
            let mut place = |action: &'static str| {
                let button = bounds(desk.cx, ids::permission_action(card, action));
                button.unwrap_or_else(|| panic!("{action} is not drawn"))
            };
            let answers = ["allow", "deny", "says"].map(&mut place);
            let [auto, always] = [AUTO, "always"].map(&mut place);
            assert_eq!(always.size.height, auto.size.height, "{tongue:?}, {wide}");
            let told = format!("{tongue:?}, {wide}");
            let is_after = |answer: &Bounds<Pixels>| {
                auto.top() >= answer.bottom() || auto.left() >= answer.right()
            };
            assert!(
                answers.iter().all(is_after),
                "{told}: Auto is amid the answers"
            );
            let follows = always.left() >= auto.right() && always.top() == auto.top();
            let is_under = always.top() >= auto.bottom() && always.left() == auto.left();
            assert!(follows || is_under, "{told}: {auto:?} {always:?}");
            let card = bounds(desk.cx, ids::permission_card(card)).expect("the card");
            let line = card.right() - auto.left() - INSIDE;
            let takes = auto.size.width + BETWEEN + always.size.width;
            assert!(
                follows == (takes <= line),
                "{told}: {takes:?} of {line:?}, in one line: {follows}"
            );
        }
    }
}

#[gpui_kit::test]
fn in_a_narrow_card_with_large_text_it_takes_a_line_of_its_own(cx: &mut TestAppContext) {
    let desk = desk(PermissionMode::Default, ("Bash", command(TESTS)), cx);
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        for percent in [100, 130] {
            desk.cx.update(|window, cx| {
                text_size::follow(TextSize::nearest(percent), cx);
                window.refresh();
            });
            desk.cx.simulate_resize(size(px(880.), px(640.)));
            for _ in 0..4 {
                frame(desk.cx);
            }
            let card = bounds(desk.cx, ids::permission_card(desk.card)).unwrap();
            for action in ["allow", "deny", "always", "says", AUTO] {
                let button = bounds(desk.cx, ids::permission_action(desk.card, action));
                let button = button.unwrap_or_else(|| panic!("{action} is not drawn"));
                let told = format!("{action}, {tongue:?}, {percent} %");
                assert!(button.right() <= card.right() + px(1.), "{told}");
                assert!(button.bottom() <= card.bottom() + px(1.), "{told}");
            }
        }
    }
    desk.cx
        .update(|_, cx| text_size::follow(TextSize::default(), cx));
}
