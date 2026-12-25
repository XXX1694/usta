use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, BusSubscription, EventBus, EventId,
    PermissionDecision, QuestionAnswer, TaskSession, TraceEvent, TraceKind, TracePayload,
    UserReply,
};
use ade_ui::{Shell, ids};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::let_cards_rest;
use crate::support::{feed, next_reply, open, open_session, project, session, trace};

const DELETES: &str = "rm -rf fixtures/old";
const INSTALLS: &str = "npm install left-pad";

struct Desk<'a> {
    _shell: Entity<Shell>,
    replies: BusSubscription,
    card: EventId,
    cx: &'a mut VisualTestContext,
}

impl Desk<'_> {
    fn label(&mut self, id: impl Into<ElementId>) -> String {
        let id = id.into();
        self.cx
            .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
    }
}

fn desk<'a>(cx: &'a mut TestAppContext, asks: impl FnOnce(&TaskSession) -> TraceEvent) -> Desk<'a> {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut waiting = session(&harbor, "Receipts", AgentStatus::NeedsYou);
    waiting.attention = Some("Asks something".to_owned());
    let card = asks(&waiting);
    let id = card.id;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(waiting.clone())),
        BusEvent::Trace(Arc::new(card)),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, waiting.id);
    let_cards_rest(cx);
    Desk {
        _shell: shell,
        replies,
        card: id,
        cx,
    }
}

fn request(of: &TaskSession, tool: &str, detail: &str, asked: Option<Asked>) -> TraceEvent {
    trace(of, TraceKind::Permission, tool).with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: tool.to_owned(),
        detail: detail.to_owned(),
        asked,
        decision: None,
    })
}

fn command(of: &TaskSession, command: &str) -> TraceEvent {
    let asked = Asked::new(AskedKind::Command, command);
    request(of, "Bash", command, Some(asked))
}

#[gpui_kit::test]
fn a_card_says_what_the_command_will_do(cx: &mut TestAppContext) {
    for (tongue, asked, told) in [
        (Tongue::English, INSTALLS, "wants to install a package"),
        (Tongue::Russian, INSTALLS, "хочет поставить пакет"),
        (Tongue::English, "x=$(y); $x", "wants to run a command"),
        (Tongue::English, DELETES, "wants to delete a folder"),
    ] {
        let _here = here(tongue);
        let mut desk = desk(cx, |of| command(of, asked));
        let card = ids::permission_card(desk.card);
        let label = desk.label(card);
        assert!(label.contains(told), "{asked}: {label}");
    }
}

#[gpui_kit::test]
fn a_file_and_a_page_are_named(cx: &mut TestAppContext) {
    for (tool, detail, told) in [
        ("Edit", "lib/split.dart", "wants to edit split.dart"),
        (
            "WebFetch",
            "https://example.com/a",
            "wants to open example.com",
        ),
        ("WebSearch", "dart money", "wants to search the web"),
    ] {
        let mut desk = desk(cx, |of| request(of, tool, detail, None));
        let card = ids::permission_card(desk.card);
        let label = desk.label(card);
        assert!(label.contains(told), "{tool}: {label}");
    }
}

#[gpui_kit::test]
fn what_cannot_be_undone_is_said_and_the_keyboard_stands_on_deny(cx: &mut TestAppContext) {
    let mut desk = desk(cx, |of| command(of, DELETES));
    let label = desk.label(ids::permission_card(desk.card));
    assert!(label.contains("This cannot be undone."), "{label}");
    press(desk.cx, "cmd-shift-a");
    assert!(has_focus(
        desk.cx,
        ids::permission_action(desk.card, "deny")
    ));
    let_cards_rest(desk.cx);
    press(desk.cx, "enter");
    let UserReply::Permission { decision, .. } = next_reply(&mut desk.replies) else {
        panic!("a decision");
    };
    assert_eq!(decision, PermissionDecision::Deny);
}

#[gpui_kit::test]
fn an_ordinary_request_is_read_first_and_a_digit_never_allows_it(cx: &mut TestAppContext) {
    let mut desk = desk(cx, |of| command(of, INSTALLS));
    let label = desk.label(ids::permission_card(desk.card));
    assert!(!label.contains("undone"), "{label}");
    press(desk.cx, "cmd-shift-a");
    assert!(!has_focus(
        desk.cx,
        ids::permission_action(desk.card, "deny")
    ));
    let_cards_rest(desk.cx);
    for digit in ["1", "2", "3"] {
        press(desk.cx, digit);
    }
    assert!(desk.replies.try_recv().is_none());
}

fn question(of: &TaskSession) -> TraceEvent {
    trace(of, TraceKind::Question, "Which").with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Where should the receipts live?".to_owned(),
        options: vec!["SQLite".to_owned(), "Files".to_owned()],
        about: vec![
            "One file, fast to search".to_owned(),
            "Easy to look into by hand".to_owned(),
        ],
        answer: None,
    })
}

#[gpui_kit::test]
fn a_digit_answers_a_question_at_once(cx: &mut TestAppContext) {
    let mut desk = desk(cx, question);
    press(desk.cx, "cmd-shift-a");
    let_cards_rest(desk.cx);
    press(desk.cx, "9");
    assert!(
        desk.replies.try_recv().is_none(),
        "there is no ninth option"
    );
    press(desk.cx, "2");
    let UserReply::Question { answer, .. } = next_reply(&mut desk.replies) else {
        panic!("an answer");
    };
    assert_eq!(answer, QuestionAnswer::Chosen { index: 1 });
    press(desk.cx, "1");
    assert!(desk.replies.try_recv().is_none(), "it is answered once");
}

#[gpui_kit::test]
fn an_option_says_what_stands_behind_it(cx: &mut TestAppContext) {
    let mut desk = desk(cx, question);
    let first = desk.label(ids::question_option(desk.card, 0));
    assert_eq!(first, "SQLite. One file, fast to search");
    let height = |desk: &mut Desk<'_>, at| {
        let option = ids::question_option(desk.card, at);
        bounds(desk.cx, option).unwrap().size.height
    };
    assert!(height(&mut desk, 0) > px(44.), "two lines are drawn");
}
