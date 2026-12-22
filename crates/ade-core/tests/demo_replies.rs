#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, DemoFeed, EventBus, PermissionDecision, PermissionMode, QuestionAnswer,
    SubagentState, Timeline, TimelineItem, TraceEvent, TraceKind, TracePayload, UserReply,
};
use common::{collect, feed, session_titled, sessions, texts, traces, wait_for};

#[tokio::test(start_paused = true)]
async fn the_agent_opens_and_closes_a_job_in_plain_words_and_its_subagents_report() {
    let events = feed(Duration::from_secs(120)).await;
    let session = session_titled(&events, "Biometric unlock on the sign-in screen");

    let said = texts(&events, session);
    assert!(
        said.first()
            .unwrap()
            .starts_with("I'll read the sign-in flow first")
    );
    assert!(said.last().unwrap().starts_with("Biometric unlock is in"));

    let ordered: Vec<Arc<TraceEvent>> = traces(&events)
        .into_iter()
        .filter(|trace| trace.session_id == session)
        .collect();
    assert_eq!(ordered[0].kind, TraceKind::Prompt);
    assert_eq!(ordered[1].kind, TraceKind::Message);

    let launches: Vec<&Arc<TraceEvent>> = ordered
        .iter()
        .filter(|trace| trace.kind == TraceKind::Subagent && trace.parent_id.is_none())
        .collect();
    let tasks: Vec<&str> = launches
        .iter()
        .map(|launch| launch.summary.as_str())
        .collect();
    assert_eq!(
        tasks,
        [
            "Reading the sign-in flow",
            "Working on the Biometrics port",
            "Working on AuthBloc",
            "Working on SignInScreen",
            "Writing AuthBloc tests",
            "Fixing the failing bloc test",
            "Reviewing the diff",
            "Walking through Sign in on iOS",
        ]
    );
    for launch in launches {
        let reports = ordered
            .iter()
            .filter(|trace| trace.kind == TraceKind::Subagent)
            .filter(|trace| trace.parent_id == Some(launch.id));
        assert_eq!(reports.count(), 1, "{} reports once", launch.summary);
    }
}

#[tokio::test(start_paused = true)]
async fn two_subagents_of_one_turn_work_side_by_side() {
    let events = feed(Duration::from_secs(120)).await;
    let session = session_titled(&events, "Currency picker remembers the last choice");
    let timeline = Timeline::from_events(
        traces(&events)
            .into_iter()
            .filter(|trace| trace.session_id == session),
    );
    let crew: Vec<(&str, SubagentState, usize)> = timeline
        .items()
        .iter()
        .filter_map(|item| match item {
            TimelineItem::Subagent(subagent) => Some((
                subagent.task().unwrap_or_default(),
                subagent.state(),
                subagent.steps(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        crew[..2],
        [
            ("Store the last currency per trip", SubagentState::Done, 2),
            (
                "Preselect the last currency in the picker",
                SubagentState::Done,
                5
            ),
        ]
    );
    let waited = sessions(&events)
        .into_iter()
        .filter(|state| state.id == session && state.waits_for_subagents)
        .map(|state| state.activity.clone().unwrap_or_default())
        .any(|line| line == "2 subagents are working");
    assert!(waited);
}

#[tokio::test(start_paused = true)]
async fn an_unanswered_question_is_closed_as_skipped() {
    let events = feed(Duration::from_secs(60)).await;
    let session = session_titled(&events, "Biometric unlock on the sign-in screen");

    let asked: Vec<Arc<TraceEvent>> = traces(&events)
        .into_iter()
        .filter(|trace| trace.session_id == session && trace.kind == TraceKind::Question)
        .collect();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].id, asked[1].id);
    let TracePayload::Question {
        question,
        options,
        answer,
        ..
    } = &asked[0].payload
    else {
        panic!("question without a question payload");
    };
    assert_eq!(
        question,
        "What should happen on a device with no biometrics enrolled?"
    );
    assert_eq!(options.len(), 3);
    assert_eq!(*answer, None);
    assert!(matches!(
        asked[1].payload,
        TracePayload::Question {
            answer: Some(QuestionAnswer::Skipped),
            ..
        }
    ));

    let waiting = sessions(&events)
        .into_iter()
        .find(|state| state.id == session && state.agent_status == AgentStatus::NeedsYou)
        .unwrap();
    assert_eq!(waiting.attention.as_deref(), Some(question.as_str()));
    assert!(
        texts(&events, session)
            .iter()
            .any(|text| text == "No preference given, so I'll take the simplest option.")
    );
}

#[tokio::test(start_paused = true)]
async fn the_user_can_answer_a_question_and_deny_a_permission_request() {
    let bus = EventBus::new(1 << 16);
    let mut subscription = bus.subscribe();
    let player = tokio::spawn(DemoFeed::new(bus.clone()).run());
    let mut seen = Vec::new();

    wait_for(
        &mut subscription,
        &mut seen,
        |event| matches!(event, BusEvent::Trace(trace) if trace.kind == TraceKind::Question),
    )
    .await;
    let Some(BusEvent::Trace(question)) = seen.last().cloned() else {
        unreachable!()
    };
    let TracePayload::Question { request_id, .. } = &question.payload else {
        unreachable!()
    };
    bus.publish_reply(UserReply::Question {
        session_id: question.session_id,
        request_id: request_id.clone(),
        answer: QuestionAnswer::Chosen { index: 2 },
    });

    wait_for(
        &mut subscription,
        &mut seen,
        |event| matches!(event, BusEvent::Trace(trace) if trace.kind == TraceKind::Permission),
    )
    .await;
    let Some(BusEvent::Trace(permission)) = seen.last().cloned() else {
        unreachable!()
    };
    let TracePayload::Permission { request_id, .. } = &permission.payload else {
        unreachable!()
    };
    bus.publish_reply(UserReply::Permission {
        session_id: permission.session_id,
        request_id: request_id.clone(),
        decision: PermissionDecision::Deny,
        reason: None,
    });
    bus.publish_reply(UserReply::PermissionMode {
        session_id: permission.session_id,
        mode: PermissionMode::Plan,
    });

    seen.extend(collect(&mut subscription, Duration::from_secs(12)).await);
    player.abort();

    let answered = traces(&seen)
        .into_iter()
        .rfind(|trace| trace.id == question.id)
        .unwrap();
    assert!(matches!(
        answered.payload,
        TracePayload::Question {
            answer: Some(QuestionAnswer::Chosen { index: 2 }),
            ..
        }
    ));
    assert!(
        texts(&seen, question.session_id)
            .iter()
            .any(|text| text == "Going with \"Fall back to the passcode prompt\".")
    );

    let denied = traces(&seen)
        .into_iter()
        .rfind(|trace| trace.id == permission.id)
        .unwrap();
    assert!(matches!(
        denied.payload,
        TracePayload::Permission {
            decision: Some(PermissionDecision::Deny),
            ..
        }
    ));
    assert!(
        texts(&seen, permission.session_id)
            .iter()
            .any(|text| text.starts_with("Understood."))
    );
    assert!(!traces(&seen).iter().any(|trace| {
        trace.session_id == permission.session_id && trace.kind == TraceKind::Command
    }));
    let resumed = sessions(&seen)
        .into_iter()
        .rfind(|state| state.id == permission.session_id)
        .unwrap();
    assert_eq!(resumed.agent_status, AgentStatus::Working);
    assert_eq!(resumed.permission_mode, PermissionMode::Plan);
}
