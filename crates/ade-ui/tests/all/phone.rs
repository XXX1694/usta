use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, Asked, AskedKind, BusEvent, BusSubscription, EventBus,
    PermissionDecision, PhoneLack, PhoneLink, PhoneNews, SessionId, Settled, TaskSession,
    TraceEvent, TraceKind, TracePayload, UserReply, time,
};
use ade_ui::command_palette::sections;
use ade_ui::{Shell, ids, toasts};
use ade_words as say;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::press;
use crate::support::pointer::bounds;
use crate::support::wakeups::let_cards_rest;
use crate::support::{
    cockpit, feed, frame, next_reply, open, open_session, project, trace, triage,
};

const LINK: &str = "https://claude.ai/code/session_01AbCdEfGhIjKlMnOpQrStUv";

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    replies: BusSubscription,
    cx: &'a mut VisualTestContext,
}

fn linked() -> PhoneLink {
    PhoneLink::On {
        id: Some("cse_1".to_owned()),
        url: Some(LINK.to_owned()),
        heard_at: time::now(),
    }
}

fn desk<'a>(cx: &'a mut TestAppContext, link: PhoneLink, agent: AgentKind) -> Desk<'a> {
    let bus = EventBus::new(64);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let harbor = project("harbor_app");
    let mut session = crate::support::session(&harbor, "Uneven splits", AgentStatus::Idle);
    session.agent = agent;
    session.phone.link = link;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let stands = cockpit(&shell, cx);
    let (ear, _) = tokio::sync::mpsc::unbounded_channel();
    stands.update(cx, |cockpit, cx| {
        cockpit.stand_in([session.id], ear, cx);
        cockpit.offer_the_phone();
    });
    open_session(&shell, cx, session.id);
    frame(cx);
    Desk {
        shell,
        session,
        replies,
        cx,
    }
}

impl Desk<'_> {
    fn becomes(&mut self, link: PhoneLink) {
        self.session.phone.link = link;
        self.session.touch();
        let told = BusEvent::Session(Arc::new(self.session.clone()));
        feed(&self.shell, self.cx, vec![told]);
        frame(self.cx);
    }

    fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn label(&mut self, id: impl Into<ElementId>) -> String {
        let id = id.into();
        let label =
            |window: &mut gpui_kit::Window| window.find(id).label().unwrap_or_default().to_owned();
        self.cx.update(|window, _| label(window))
    }

    fn clicks(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        frame(self.cx);
    }

    fn told(&mut self) -> PhoneNews {
        match next_reply(&mut self.replies) {
            UserReply::Phone { session_id, news } => {
                assert_eq!(session_id, self.session.id);
                news
            }
            other => panic!("not about the phone: {other:?}"),
        }
    }

    fn asks(&mut self, event: TraceEvent) {
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(event))]);
        let_cards_rest(self.cx);
    }
}

fn permission(of: &TaskSession, decided: Option<PermissionDecision>) -> TraceEvent {
    let mut asked = Asked::new(AskedKind::Command, "make world");
    asked.in_terminal = decided.is_none();
    let row = trace(of, TraceKind::Permission, "Bash");
    row.with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "make world".to_owned(),
        asked: decided.is_none().then_some(asked),
        decision: decided,
        settled: Some(Settled::Elsewhere),
    })
}

fn settles(event: &TraceEvent, by: PermissionDecision, how: Settled) -> TraceEvent {
    let mut event = event.clone();
    if let TracePayload::Permission {
        decision, settled, ..
    } = &mut event.payload
    {
        (*decision, *settled) = (Some(by), Some(how));
    }
    event.finished()
}

#[gpui_kit::test]
fn a_session_is_sent_to_the_phone_and_the_wish_can_be_taken_back(cx: &mut TestAppContext) {
    let mut desk = desk(cx, PhoneLink::Off, AgentKind::Claude);
    desk.clicks(ids::SESSION_PHONE);
    assert!(desk.shows(ids::PHONE_CARD));
    assert!(!desk.shows(ids::PHONE_CODE), "there is no link yet");
    desk.clicks(ids::PHONE_ACT);
    assert_eq!(desk.told(), PhoneNews::Wanted);
    desk.becomes(PhoneLink::AfterTheTurn);
    assert_eq!(desk.label(ids::PHONE_ACT), "Cancel");
    desk.clicks(ids::PHONE_ACT);
    assert_eq!(desk.told(), PhoneNews::NotWanted);
    desk.becomes(PhoneLink::Asked { since: time::now() });
    assert!(!desk.shows(ids::PHONE_ACT), "nothing can be done but wait");
}

#[gpui_kit::test]
fn a_linked_session_shows_its_link_as_a_picture_and_to_copy(cx: &mut TestAppContext) {
    let mut desk = desk(cx, linked(), AgentKind::Claude);
    let spoken = desk.label(ids::SESSION_PHONE);
    assert!(spoken.starts_with("Phone, connected"), "{spoken}");
    desk.clicks(ids::SESSION_PHONE);
    assert_eq!(desk.label(ids::PHONE_CODE), "Link for the phone");
    desk.clicks(ids::PHONE_COPY);
    let copied = desk.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(LINK));
    desk.becomes(PhoneLink::Lost { at: time::now() });
    assert!(!desk.shows(ids::PHONE_CODE));
    assert_eq!(desk.label(ids::PHONE_ACT), "Connect again");
}

#[gpui_kit::test]
fn what_is_missing_stands_in_the_place_of_the_invitation(cx: &mut TestAppContext) {
    let refused = PhoneLink::Refused {
        lack: PhoneLack::Offline,
    };
    let mut desk = desk(cx, refused, AgentKind::Claude);
    desk.clicks(ids::SESSION_PHONE);
    assert_eq!(desk.label(ids::PHONE_ACT), "Try again");
    desk.clicks(ids::PHONE_ACT);
    assert_eq!(desk.told(), PhoneNews::Wanted);
    desk.becomes(PhoneLink::Refused {
        lack: PhoneLack::ByOrganization,
    });
    assert!(!desk.shows(ids::PHONE_ACT), "nobody here can mend it");
}

#[gpui_kit::test]
fn the_palette_offers_to_disconnect_only_a_phone_that_is_there(cx: &mut TestAppContext) {
    let mut desk = desk(cx, PhoneLink::Off, AgentKind::Claude);
    let offers = |desk: &mut Desk<'_>| {
        let cockpit = cockpit(&desk.shell, desk.cx);
        cockpit.read_with(desk.cx, |cockpit, cx| {
            let rows = sections(cockpit, cx).into_iter().flat_map(|it| it.rows);
            let mut labels = rows.map(|row| row.label.to_string());
            labels.any(|label| label == say::phone::disconnect_command())
        })
    };
    assert!(!offers(&mut desk));
    desk.becomes(linked());
    assert!(offers(&mut desk));
}

#[gpui_kit::test]
fn nobody_but_claude_has_a_phone(cx: &mut TestAppContext) {
    let mut codex = desk(cx, linked(), AgentKind::Codex);
    assert!(!codex.shows(ids::SESSION_PHONE));
    let mut claude = desk(cx, linked(), AgentKind::Claude);
    assert!(claude.shows(ids::SESSION_PHONE));
}

#[gpui_kit::test]
fn in_a_narrow_window_only_a_phone_that_is_there_stands_in_the_head(cx: &mut TestAppContext) {
    let mut desk = desk(cx, PhoneLink::Off, AgentKind::Claude);
    desk.cx.simulate_resize(size(px(880.), px(640.)));
    frame(desk.cx);
    assert!(!desk.shows(ids::SESSION_PHONE), "it is in the menu");
    desk.becomes(linked());
    assert!(desk.shows(ids::SESSION_PHONE));
}

#[gpui_kit::test]
fn a_shown_request_has_the_whole_command_and_no_answer_here(cx: &mut TestAppContext) {
    let mut desk = desk(cx, linked(), AgentKind::Claude);
    let card = permission(&desk.session, None);
    let id = card.id;
    desk.asks(card);
    assert!(desk.shows(ids::permission_card(id)));
    for answer in ["allow", "deny", "always"] {
        assert!(!desk.shows(ids::permission_action(id, answer)), "{answer}");
    }
    assert!(desk.shows(ids::permission_action(id, "terminal")));
    assert!(desk.shows(ids::permission_action(id, "moved")));
}

#[gpui_kit::test]
fn the_options_of_a_shown_question_can_be_read_and_not_pressed(cx: &mut TestAppContext) {
    let mut desk = desk(cx, linked(), AgentKind::Claude);
    let card = trace(&desk.session, TraceKind::Question, "Which?");
    let card = card.with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Which?".to_owned(),
        options: vec!["Tea".to_owned(), "Coffee".to_owned()],
        about: Vec::new(),
        several: None,
        answer: None,
        settled: Some(Settled::Elsewhere),
    });
    let id = card.id;
    desk.asks(card);
    assert!(desk.shows(ids::question_card(id)));
    assert!(!desk.shows(ids::question_option(id, 0)));
    desk.cx.update(|window, cx| {
        window.press("cmd-shift-a", cx);
        window.press("1", cx);
    });
    frame(desk.cx);
    assert!(desk.replies.try_recv().is_none(), "the key is silent");
}

#[gpui_kit::test]
fn a_denial_that_did_not_hold_is_seen_without_opening_anything(cx: &mut TestAppContext) {
    let mut desk = desk(cx, linked(), AgentKind::Claude);
    let asked = permission(&desk.session, Some(PermissionDecision::AllowOnce));
    let id = asked.id;
    desk.asks(settles(
        &asked,
        PermissionDecision::AllowOnce,
        Settled::Sent,
    ));
    assert_eq!(desk.label(ids::decided(id)), "Allowing…");
    let denied = settles(&asked, PermissionDecision::Deny, Settled::Elsewhere);
    desk.asks(denied);
    assert_eq!(desk.label(ids::decided(id)), "Denied elsewhere");
    let against = settles(&asked, PermissionDecision::AllowOnce, Settled::AgainstMine);
    let mut ran = crate::support::command(&desk.session, "make world");
    ran.started_at = asked.started_at - chrono::Duration::milliseconds(5);
    desk.asks(ran);
    desk.asks(against);
    assert_eq!(
        desk.label(ids::decided(id)),
        "You denied it, but it ran: it was allowed elsewhere"
    );
    desk.cx.simulate_resize(size(px(880.), px(640.)));
    let_cards_rest(desk.cx);
    let row = bounds(desk.cx, ids::permission_card(id)).unwrap();
    let word = bounds(desk.cx, ids::decided(id)).unwrap();
    assert!(word.right() <= row.right(), "{word:?} in {row:?}");
}

#[gpui_kit::test]
fn the_second_answer_is_told_that_it_is_late(cx: &mut TestAppContext) {
    let mut desk = desk(cx, linked(), AgentKind::Claude);
    let mut card = permission(&desk.session, None);
    if let TracePayload::Permission { asked, settled, .. } = &mut card.payload {
        (*asked, *settled) = (None, None);
    }
    let id = card.id;
    desk.asks(card);
    let first = UserReply::Permission {
        session_id: desk.session.id,
        request_id: "permission-1".to_owned(),
        decision: PermissionDecision::Deny,
        reason: None,
    };
    let answered = cockpit(&desk.shell, desk.cx);
    answered.read_with(desk.cx, |cockpit, _| assert!(cockpit.reply(first.clone())));
    assert_eq!(next_reply(&mut desk.replies), first);
    desk.clicks(ids::permission_action(id, "allow"));
    assert!(desk.replies.try_recv().is_none(), "one answer, not two");
    let shown = desk.cx.update(|_, cx| toasts::shown(cx));
    let said: Vec<&str> = shown.iter().map(|toast| &**toast.message()).collect();
    assert_eq!(said, ["Already answered"]);
}

#[gpui_kit::test]
fn a_key_of_home_does_not_answer_what_waits_on_the_phone(cx: &mut TestAppContext) {
    let mut desk = desk(cx, linked(), AgentKind::Claude);
    desk.session.agent_status = AgentStatus::NeedsYou;
    desk.session.attention = Some("Which?".to_owned());
    desk.becomes(linked());
    let card = permission(&desk.session, None);
    desk.asks(card);
    let home = cockpit(&desk.shell, desk.cx);
    home.update(desk.cx, |cockpit, cx| cockpit.show_home(cx));
    frame(desk.cx);
    let grant = |id: SessionId, answer: &'static str| ids::home_grant(id, answer);
    let id = desk.session.id;
    assert!(!desk.shows(grant(id, "allow")) && !desk.shows(grant(id, "deny")));
    assert_eq!(desk.label(ids::home_answer(id)), "Answer in terminal");
    let beside = desk.label(ids::pill(id));
    assert!(beside.contains("Which?"), "{beside}");
    assert!(!beside.contains("terminal"), "{beside}");
}

fn announced(against: bool, answers: bool, cx: &mut TestAppContext) -> usize {
    let mut desk = desk(cx, linked(), AgentKind::Claude);
    desk.cx
        .update(|_, cx| cx.set_app_identity("dev.usta.test", "Usta"));
    let mut card = permission(&desk.session, None);
    if let TracePayload::Permission { asked, settled, .. } = &mut card.payload {
        (*asked, *settled) = (None, None);
    }
    desk.asks(card.clone());
    if answers {
        desk.clicks(ids::permission_action(card.id, "deny"));
    }
    let how = match against {
        true => Settled::AgainstMine,
        false => Settled::Here,
    };
    let told = settles(&card, PermissionDecision::AllowOnce, how);
    desk.asks(told.clone());
    desk.asks(told);
    desk.cx.shown_system_notifications().len()
}

#[gpui_kit::test]
fn only_a_denial_given_here_that_did_not_hold_calls_the_person_once(cx: &mut TestAppContext) {
    assert_eq!(announced(true, true, cx), 1);
}

#[gpui_kit::test]
fn an_old_row_of_a_race_calls_nobody_again(cx: &mut TestAppContext) {
    assert_eq!(announced(true, false, cx), 0);
}

#[gpui_kit::test]
fn an_answer_that_held_calls_nobody(cx: &mut TestAppContext) {
    assert_eq!(announced(false, true, cx), 0);
}

#[gpui_kit::test]
fn the_triage_answers_nothing_that_waits_on_the_phone(cx: &mut TestAppContext) {
    let mut desk = triage::desk(cx);
    let harbor = project("harbor_app");
    desk.hears(vec![BusEvent::Project(Arc::new(harbor.clone()))]);
    for title in ["Splits", "Export"] {
        let waiting = desk.asking(&harbor, title);
        let mut card = triage::question(&waiting, title);
        if let TracePayload::Question { settled, .. } = &mut card.payload {
            *settled = Some(Settled::Elsewhere);
        }
        desk.tells(card);
    }
    press(desk.cx, triage::KEY);
    for place in 1..=2 {
        assert_eq!(desk.place(), Some((place, 2)));
        let_cards_rest(desk.cx);
        let card = desk.here().and_then(|here| here.card).unwrap();
        assert!(bounds(desk.cx, ids::question_card(card)).is_some());
        assert!(bounds(desk.cx, ids::question_option(card, 0)).is_none());
        press(desk.cx, "1");
        assert!(desk.replies.try_recv().is_none(), "the key is silent");
        press(desk.cx, triage::KEY);
    }
}
