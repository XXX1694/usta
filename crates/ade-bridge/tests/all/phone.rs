use std::time::{Duration, Instant};

use ade_core::{
    AgentStatus, Asked, BusEvent, Guest, PermissionDecision, PhoneLink, PhoneNews, QuestionAnswer,
    Settled, TaskSession, TraceEvent, TracePayload, UserReply, time,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};

use crate::checkpoints::repository;
use crate::support::phone::{
    ID, LINK, a_moment, asks, chosen, decided, hears, holds, is_linked, opens, shows_what_is_asked,
    url_of,
};
use crate::support::{Rig, answer_on, bash, hook, rig, waiting_card};

fn asked(card: &TraceEvent) -> Asked {
    match &card.payload {
        TracePayload::Permission { asked, .. } => asked.clone().unwrap(),
        other => panic!("not a permission: {other:?}"),
    }
}

fn says(rig: &Rig, news: PhoneNews) {
    rig.bus.publish_reply(UserReply::Phone {
        session_id: rig.session.id,
        news,
    });
}

async fn shown(rig: &mut Rig, extra: Value) -> TraceEvent {
    let begun = Instant::now();
    let answer = answer_on(asks(rig, extra).await).await;
    assert_eq!(answer, (204, String::new()), "the terminal keeps it");
    assert!(begun.elapsed() < Duration::from_secs(5), "it is not held");
    rig.until("the card", waiting_card).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_is_held_beside_the_phone_unless_the_person_said_otherwise() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let (request, card) = holds(&mut rig, bash("toolu_1", "make")).await;
    a_moment().await;
    assert!(!request.is_finished(), "the hook waits for the person");
    assert!(!card.waits_in_terminal() && !card.is_shown_elsewhere());
    rig.allows(&card);
    let (status, body) = request.await.unwrap();
    assert!(status == 200 && body.contains("\"allow\""), "{body}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shown_question_goes_to_the_phone_at_once_and_its_card_only_tells() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    is_linked(&mut rig).await;
    let card = shown(&mut rig, bash("toolu_1", "make all")).await;
    assert!(card.waits_in_terminal() && card.is_shown_elsewhere());
    assert_eq!(asked(&card).text, "make all", "the command is whole");
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::NeedsYou);
    rig.allows(&card);
    rig.quiet().await;
    assert_eq!(
        decided(&rig.row(card.id)).0,
        None,
        "nothing here answers it"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn another_agent_has_no_phone_so_its_question_is_held_here() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    let guest = Guest::named("gemini", "Gemini CLI").always_asking(true);
    let folder = rig.session.project_root.clone();
    rig.session = TaskSession::new("Round the total", "", folder).with_guest(guest);
    rig.bus.publish_session(rig.session.clone());
    let prompt = json!({ "prompt": "Build it" });
    let session = hears(&mut rig, "UserPromptSubmit", prompt, Some(ID)).await;
    assert_eq!(session.phone.link, PhoneLink::Off);
    let (request, card) = holds(&mut rig, bash("toolu_1", "make")).await;
    a_moment().await;
    assert!(!request.is_finished(), "it waits for the person here");
    assert!(!card.waits_in_terminal() && !card.is_shown_elsewhere());
    rig.allows(&card);
    let (status, body) = request.await.unwrap();
    assert!(status == 200 && body.contains("\"allow\""), "{body}");
}

#[tokio::test]
#[ignore = "sharp"]
async fn sharp_a_shown_question_is_let_go_within_200_ms() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    is_linked(&mut rig).await;
    let begun = Instant::now();
    let answer = answer_on(asks(&rig, bash("toolu_1", "make")).await).await;
    let took = begun.elapsed();
    assert_eq!(answer.0, 204);
    assert!(took < Duration::from_millis(200), "{took:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn without_the_phone_a_question_is_held_whatever_the_settings_say() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    is_linked(&mut rig).await;
    let body = hook("PermissionRequest", bash("toolu_1", "make"));
    let stream = opens(&rig, "/ask/PermissionRequest", &body, None).await;
    let request = tokio::spawn(answer_on(stream));
    let card = rig.until("the card", waiting_card).await;
    a_moment().await;
    assert!(!request.is_finished());
    assert!(!card.is_shown_elsewhere());
    request.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_command_allowed_elsewhere_closes_its_card_before_it_ends() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    is_linked(&mut rig).await;
    let call = bash("toolu_1", "make world");
    hears(&mut rig, "PreToolUse", call.clone(), Some(ID)).await;
    let card = shown(&mut rig, call.clone()).await;
    rig.bus.publish_reply(UserReply::AnsweredInTerminal {
        session_id: rig.session.id,
    });
    rig.quiet().await;
    let row = rig.row(card.id);
    let unknown = (
        Some(PermissionDecision::Cancelled),
        Some(Settled::Elsewhere),
    );
    assert_eq!(decided(&row), unknown, "how is not known yet");
    assert!(!row.is_running());
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
    let mut ran = call;
    ran["tool_response"] = json!({ "stdout": "", "stderr": "" });
    hears(&mut rig, "PostToolUse", ran, Some(ID)).await;
    let allowed = (
        Some(PermissionDecision::AllowOnce),
        Some(Settled::Elsewhere),
    );
    assert_eq!(decided(&rig.row(card.id)), allowed);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_guard_asks_about_is_held_even_when_the_rest_is_shown() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    is_linked(&mut rig).await;
    let folder = repository();
    std::fs::write(folder.path().join(".env"), "KEY=1\n").unwrap();
    let mut risky = bash("toolu_1", "git add .env");
    risky["cwd"] = folder.path().display().to_string().into();
    let mut merges = bash("toolu_2", "gh pr merge 5 --squash");
    merges["cwd"] = risky["cwd"].clone();
    for asked in [risky, merges] {
        let (request, card) = holds(&mut rig, asked).await;
        a_moment().await;
        assert!(!request.is_finished());
        assert!(!card.is_shown_elsewhere(), "Allow and Deny are there");
        rig.allows(&card);
        assert_eq!(request.await.unwrap().0, 200);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shown_question_keeps_its_options_and_takes_the_answer_of_the_phone() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    is_linked(&mut rig).await;
    let mut question = json!({
        "tool_name": "AskUserQuestion",
        "tool_use_id": "toolu_question",
        "tool_input": { "questions": [
            { "question": "Which?", "options": [{ "label": "Tea" }, { "label": "Coffee" }] },
        ] },
    });
    let answer = answer_on(asks(&rig, question.clone()).await).await;
    assert_eq!(answer, (204, String::new()));
    let card = rig
        .until("the question", |event| match event {
            BusEvent::Trace(row) if row.awaits_user() => Some(TraceEvent::clone(row)),
            _ => None,
        })
        .await;
    let TracePayload::Question { options, .. } = &card.payload else {
        panic!("not a question");
    };
    assert_eq!(options, &["Tea", "Coffee"]);
    assert!(card.waits_in_terminal() && card.is_shown_elsewhere());
    question["tool_response"] = json!({ "answers": { "Which?": "Coffee" } });
    hears(&mut rig, "PostToolUse", question, Some(ID)).await;
    let coffee = Some(QuestionAnswer::Chosen { index: 1 });
    let told = chosen(&rig.row(card.id));
    assert_eq!(told, (coffee, Some(Settled::Elsewhere)));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_is_taken_from_the_conversation_and_only_from_claude_ai() {
    let mut rig = rig().await;
    let talk = rig.home.path().join("talk.jsonl");
    std::fs::write(&talk, "").unwrap();
    let start = json!({ "source": "startup", "transcript_path": talk });
    hears(&mut rig, "SessionStart", start, None).await;
    let line = |url: &str| {
        let told = json!({ "type": "system", "subtype": "bridge_status", "url": url });
        format!("{told}\n")
    };
    std::fs::write(&talk, line("https://evil.example/code/session_1")).unwrap();
    let session = hears(&mut rig, "PreToolUse", bash("toolu_1", "ls"), None).await;
    assert_eq!(session.phone.link, PhoneLink::Off);
    std::fs::write(
        &talk,
        line("https://evil.example/code/session_1") + &line(LINK),
    )
    .unwrap();
    let session = hears(&mut rig, "PreToolUse", bash("toolu_2", "ls"), Some(ID)).await;
    assert_eq!(url_of(&session), Some(LINK));
    assert!(session.phone.seen_at.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn one_silent_hook_is_an_accident_and_two_are_a_lost_phone() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let session = hears(&mut rig, "PreToolUse", bash("toolu_1", "ls"), None).await;
    assert!(session.phone.link.is_on(), "one is not enough");
    hears(&mut rig, "PreToolUse", bash("toolu_2", "ls"), Some(ID)).await;
    let session = hears(&mut rig, "PreToolUse", bash("toolu_3", "ls"), None).await;
    assert!(session.phone.link.is_on(), "it was heard in between");
    let session = hears(&mut rig, "PreToolUse", bash("toolu_4", "ls"), None).await;
    assert!(
        matches!(session.phone.link, PhoneLink::Lost { .. }),
        "{:?}",
        session.phone
    );
    let session = hears(&mut rig, "PreToolUse", bash("toolu_5", "ls"), Some(ID)).await;
    assert!(session.phone.link.is_on(), "and it comes back by itself");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_comes_back_with_the_conversation_is_shown_unasked() {
    let mut rig = rig().await;
    let start = json!({ "source": "resume" });
    let session = hears(&mut rig, "SessionStart", start, None).await;
    assert_eq!(session.phone.link, PhoneLink::Off);
    assert_eq!(session.phone.wanted, None);
    is_linked(&mut rig).await;
    let ended = hears(&mut rig, "SessionEnd", json!({ "reason": "other" }), None).await;
    assert_eq!(ended.phone.wanted, None, "nobody asked for it");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wish_waits_for_the_turn_and_can_be_taken_back() {
    let mut rig = rig().await;
    hears(
        &mut rig,
        "UserPromptSubmit",
        json!({ "prompt": "Go" }),
        None,
    )
    .await;
    says(&rig, PhoneNews::Wanted);
    rig.quiet().await;
    let phone = rig.latest_session().phone;
    assert_eq!(
        (phone.link, phone.wanted),
        (PhoneLink::AfterTheTurn, Some(true))
    );
    says(&rig, PhoneNews::NotWanted);
    rig.quiet().await;
    let phone = rig.latest_session().phone;
    assert_eq!((phone.link, phone.wanted), (PhoneLink::Off, None));

    says(&rig, PhoneNews::Wanted);
    says(&rig, PhoneNews::Asked);
    says(&rig, PhoneNews::Linked(LINK.to_owned()));
    rig.quiet().await;
    assert_eq!(url_of(&rig.latest_session()), Some(LINK));
    says(&rig, PhoneNews::NotWanted);
    rig.quiet().await;
    let phone = rig.latest_session().phone;
    assert!(
        phone.link.is_on(),
        "the person disconnects it in the terminal"
    );
    assert_eq!(
        phone.wanted,
        Some(false),
        "and the next start is without it"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_phone_is_remembered_by_the_time_it_went_away() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    for tool in ["toolu_1", "toolu_2"] {
        hears(&mut rig, "PreToolUse", bash(tool, "ls"), None).await;
    }
    let lost_at = rig.latest_session().phone.lost_at.expect("it went away");
    says(&rig, PhoneNews::Wanted);
    rig.quiet().await;
    let phone = rig.latest_session().phone;
    assert_eq!(phone.link, PhoneLink::AfterTheTurn);
    assert_eq!(
        phone.lost_at,
        Some(lost_at),
        "a link older than that is dead"
    );
    let start = json!({ "source": "resume" });
    let started = hears(&mut rig, "SessionStart", start, None).await;
    assert_eq!(started.phone.lost_at, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_the_person_sent_away_is_gone_at_the_first_sign() {
    for is_seen in [true, false] {
        let mut rig = rig().await;
        is_linked(&mut rig).await;
        says(&rig, PhoneNews::NotWanted);
        rig.quiet().await;
        assert!(rig.latest_session().phone.link.is_on(), "not pressed yet");
        match is_seen {
            true => says(&rig, PhoneNews::Left),
            false => {
                hears(&mut rig, "PreToolUse", bash("toolu_1", "ls"), None).await;
            }
        }
        rig.quiet().await;
        let phone = rig.latest_session().phone;
        assert_eq!(
            phone.link,
            PhoneLink::Off,
            "seen {is_seen}: nothing is lost"
        );
        assert_eq!(phone.wanted, Some(false));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_that_is_read_late_brings_no_lost_phone_back() {
    let mut rig = rig().await;
    let talk = rig.home.path().join("talk.jsonl");
    std::fs::write(&talk, "").unwrap();
    let start = json!({ "source": "startup", "transcript_path": talk });
    hears(&mut rig, "SessionStart", start, None).await;
    let line = |url: &str, at: DateTime<Utc>| {
        let told = json!({
            "type": "system", "subtype": "bridge_status", "url": url, "timestamp": at.to_rfc3339(),
        });
        format!("{told}\n")
    };
    let mut said = line(LINK, time::now());
    std::fs::write(&talk, &said).unwrap();
    for news in [
        PhoneNews::Wanted,
        PhoneNews::Asked,
        PhoneNews::Linked(LINK.to_owned()),
    ] {
        says(&rig, news);
    }
    rig.quiet().await;
    for tool in ["toolu_1", "toolu_2"] {
        hears(&mut rig, "PreToolUse", bash(tool, "ls"), None).await;
    }
    let is_lost = |rig: &Rig| matches!(rig.latest_session().phone.link, PhoneLink::Lost { .. });
    assert!(is_lost(&rig), "a line that was known kept it alive");
    let another = "https://claude.ai/code/session_02";
    said += &line(another, time::now() - TimeDelta::minutes(5));
    std::fs::write(&talk, &said).unwrap();
    hears(&mut rig, "PreToolUse", bash("toolu_3", "ls"), None).await;
    assert!(is_lost(&rig), "that link is older than the loss");
    said += &line(another, time::now() + TimeDelta::seconds(1));
    std::fs::write(&talk, &said).unwrap();
    let session = hears(&mut rig, "PreToolUse", bash("toolu_4", "ls"), Some(ID)).await;
    assert_eq!(url_of(&session), Some(another));
}
