use ade_core::{PhoneLink, SessionId, Settled, Stage, TaskSession, TraceEvent, TraceKind};
use ade_core::{TracePayload, time};
use ade_terminal::reading::Reading;

use super::known::{Known, Next};
use super::menu::Menu;
use super::*;

fn session(link: PhoneLink, status: AgentStatus) -> TaskSession {
    let mut session = TaskSession::new("Totals", "", "/work/shop").with_agent_status(status);
    session.phone.link = link;
    session
}

fn linked() -> PhoneLink {
    PhoneLink::On {
        id: Some("cse_1".to_owned()),
        url: Some("https://claude.ai/code/session_1".to_owned()),
        heard_at: time::now(),
    }
}

#[test]
fn a_menu_is_answered_two_seconds_after_it_is_gone() {
    let mut menu = Menu::default();
    let looks = [
        (Reading::Rests, false),
        (Reading::Asks, false),
        (Reading::Rests, false),
        (Reading::Rests, false),
        (Reading::Unclear, false),
        (Reading::Rests, false),
        (Reading::Rests, true),
    ];
    for (at, (reading, is_answered)) in looks.into_iter().enumerate() {
        assert_eq!(menu.is_answered(reading), is_answered, "look {at}");
    }
}

#[tokio::test(start_paused = true)]
async fn the_mac_stays_awake_an_hour_for_an_answer_from_the_phone() {
    let asks = Known::of(Arc::new(session(linked(), AgentStatus::NeedsYou)));
    assert!(asks.waits_for_an_answer());
    tokio::time::advance(Duration::from_secs(59 * 60)).await;
    assert!(asks.waits_for_an_answer());
    tokio::time::advance(Duration::from_secs(60)).await;
    assert!(!asks.waits_for_an_answer(), "nobody answers any more");
    let here = Known::of(Arc::new(session(PhoneLink::Off, AgentStatus::NeedsYou)));
    assert!(!here.waits_for_an_answer(), "nobody can answer from afar");
}

#[test]
fn only_what_is_awaited_is_looked_at() {
    let now = time::now();
    for (link, is_looked_at) in [
        (PhoneLink::Off, false),
        (PhoneLink::AfterTheTurn, true),
        (PhoneLink::Asked { since: now }, true),
        (linked(), false),
        (PhoneLink::Lost { at: now }, false),
    ] {
        let known = Known::of(Arc::new(session(link.clone(), AgentStatus::Idle)));
        assert_eq!(known.is_to_be_looked_at(), is_looked_at, "{link:?}");
    }
    let mut known = Known::of(Arc::new(session(linked(), AgentStatus::Idle)));
    let card = |settled| {
        let row = TraceEvent::new(
            SessionId::new(),
            Stage::Direct,
            "claude",
            TraceKind::Question,
            "",
        );
        row.with_payload(TracePayload::Question {
            request_id: "question-1".to_owned(),
            question: "Tea or coffee?".to_owned(),
            options: vec!["Tea".to_owned(), "Coffee".to_owned()],
            about: Vec::new(),
            several: None,
            answer: None,
            settled,
        })
    };
    known.learns_of_a_card(&card(None));
    assert!(!known.is_to_be_looked_at(), "Usta holds it itself");
    known.learns_of_a_card(&card(Some(Settled::Elsewhere)));
    assert!(known.is_to_be_looked_at(), "the terminal has it");
}

#[test]
fn the_command_is_sent_only_when_nothing_else_stands_in_the_line() {
    let ours = Some("/remote-control");
    let hinted = Some("/remote-control [name]");
    let words = Some("half a thought/remote-control");
    let before = Some("/remote-controlhalf a thought");
    for (is_free, draft, is_sent) in [
        (true, ours, Next::Enter),
        (true, hinted, Next::Enter),
        (true, None, Next::Type),
        (true, words, Next::Wait),
        (true, before, Next::Wait),
        (false, ours, Next::Wait),
        (false, None, Next::Wait),
    ] {
        assert_eq!(Next::of(is_free, draft), is_sent, "{is_free} {draft:?}");
    }
}

#[test]
fn a_phone_on_its_way_out_is_watched_and_not_for_ever() {
    let mut leaving = session(linked(), AgentStatus::Idle);
    leaving.phone.wanted = Some(false);
    let known = Known::of(Arc::new(leaving));
    assert!(known.is_to_be_looked_at(), "the person may press it now");
}
