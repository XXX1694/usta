use ade_core::{
    AgentStatus, BusEvent, DiffStat, PermissionDecision, QuestionAnswer, TraceKind, TracePayload,
    UserReply,
};
use serde_json::Value;

use crate::support::{self, Rig, Step, fixture, rig};

fn pending_card(event: &BusEvent) -> Option<String> {
    let BusEvent::Trace(trace) = event else {
        return None;
    };
    match &trace.payload {
        TracePayload::Permission {
            request_id,
            decision: None,
            ..
        } => Some(request_id.clone()),
        TracePayload::Question {
            request_id,
            answer: None,
            ..
        } => Some(request_id.clone()),
        _ => None,
    }
}

async fn replay(
    rig: &mut Rig,
    steps: Vec<Step>,
    mut reply: impl FnMut(&Step, String, usize) -> UserReply,
) -> Vec<Value> {
    let mut answers = Vec::new();
    for step in steps {
        let path = rig.path(&step);
        let body = step.body.to_string();
        match step.route.as_str() {
            "ask" => {
                let (port, token, session) = (
                    rig.bridge.port(),
                    rig.bridge.token().to_owned(),
                    rig.session.id.to_string(),
                );
                let request = tokio::spawn(async move {
                    support::post(port, &path, Some(&token), Some(&session), &body).await
                });
                let card = rig
                    .until("a card that waits for the user", pending_card)
                    .await;
                rig.bus.publish_reply(reply(&step, card, answers.len()));
                let (status, body) = request.await.unwrap();
                assert_eq!(status, 200, "{body}");
                answers.push(serde_json::from_str(&body).unwrap());
            }
            "status" => {
                let (status, line) = rig.send("/status/", &body).await;
                assert_eq!(status, 200);
                assert!(line.starts_with("Opus 5.5"), "{line}");
            }
            _ => assert_eq!(rig.send(&path, &body).await.0, 204),
        }
    }
    rig.quiet().await;
    answers
}

#[tokio::test(flavor = "multi_thread")]
async fn a_recorded_session_becomes_a_timeline_with_cards_and_edits() {
    let mut rig = rig().await;
    let session = rig.session.id;
    let answers = replay(&mut rig, fixture("edits.jsonl"), |step, card, asked| {
        if step.body["tool_name"] == "AskUserQuestion" {
            UserReply::Question {
                session_id: session,
                request_id: card,
                answer: QuestionAnswer::Chosen { index: 1 },
            }
        } else {
            UserReply::Permission {
                session_id: session,
                request_id: card,
                decision: if asked == 0 {
                    PermissionDecision::AllowOnce
                } else {
                    PermissionDecision::AllowAlways
                },
                reason: None,
            }
        }
    })
    .await;

    let decision = |answer: &Value| answer["hookSpecificOutput"]["decision"].clone();
    assert_eq!(decision(&answers[0])["behavior"], "allow");
    assert!(decision(&answers[0]).get("updatedPermissions").is_none());
    assert_eq!(decision(&answers[1])["behavior"], "allow");
    assert_eq!(
        decision(&answers[1])["updatedPermissions"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let question = decision(&answers[2]);
    assert_eq!(question["behavior"], "allow");
    assert_eq!(question["updatedInput"]["answers"]["Pick a color?"], "Blue");
    assert_eq!(question["updatedInput"]["questions"][0]["header"], "Color");

    let rows = rig.rows();
    let kinds: Vec<TraceKind> = rows.iter().map(|row| row.kind).collect();
    assert_eq!(
        kinds,
        [
            TraceKind::Prompt,
            TraceKind::Permission,
            TraceKind::Message,
            TraceKind::FileEdit,
            TraceKind::Permission,
            TraceKind::FileEdit,
            TraceKind::Question,
            TraceKind::Message,
        ]
    );
    assert!(rows.iter().all(|row| !row.is_running()));
    assert!(rows[0].summary.starts_with("Do exactly these steps"));
    let decisions: Vec<Option<PermissionDecision>> = rows
        .iter()
        .filter_map(|row| match &row.payload {
            TracePayload::Permission { decision, .. } => Some(*decision),
            _ => None,
        })
        .collect();
    assert_eq!(
        decisions,
        [
            Some(PermissionDecision::AllowOnce),
            Some(PermissionDecision::AllowAlways)
        ]
    );
    assert_eq!(rows[3].summary, "Create note.txt (+1 −0)");
    assert_eq!(rows[5].summary, "Edit note.txt (+1 −1)");
    let TracePayload::FileEdit { path, diff, .. } = &rows[5].payload else {
        panic!("the edit carries a diff");
    };
    assert_eq!(path, "/tmp/usta-probe/work/note.txt");
    assert!(diff.starts_with("@@ -1,1 +1,1 @@\n-one"), "{diff}");
    assert!(diff.contains("+two"));
    let TracePayload::Question {
        question,
        options,
        answer,
        ..
    } = &rows[6].payload
    else {
        panic!("the question is a card");
    };
    assert_eq!(question, "Pick a color?");
    assert_eq!(options, &["Red", "Blue"]);
    assert_eq!(*answer, Some(QuestionAnswer::Chosen { index: 1 }));
    let TracePayload::Text { text } = &rows[7].payload else {
        panic!("the last message has text");
    };
    assert!(text.starts_with("Blue\n\nTea is"), "{text}");
    assert_eq!(text.matches("Tea is the second").count(), 1);

    let last = rig.latest_session();
    assert_eq!(last.agent_status, AgentStatus::ReadyForReview);
    assert_eq!(
        last.diff,
        DiffStat {
            added: 2,
            removed: 1,
            files: 1
        }
    );
    assert_eq!(last.title, "Task alpha and beta test run");
    assert!(last.prompt.starts_with("Do exactly these steps"));
    assert_eq!(last.model.as_deref(), Some("Opus 5.5"));
    assert_eq!(last.context.unwrap().window_tokens, 1_000_000);
    assert_eq!(last.plan.unwrap().weekly_percent, Some(30));
    assert_eq!(last.attention, None);
    let cleared = "6020c294";
    assert!(last.agent_session.unwrap().starts_with(cleared));
    assert!(
        last.transcript
            .unwrap()
            .to_string_lossy()
            .ends_with(".jsonl")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_recorded_command_runs_after_it_is_allowed() {
    let mut rig = rig().await;
    let session = rig.session.id;
    let mut waiting = Vec::new();
    let steps = fixture("bash.jsonl");
    let answers = replay(&mut rig, steps, |_, card, _| {
        waiting.push(card.clone());
        UserReply::Permission {
            session_id: session,
            request_id: card,
            decision: PermissionDecision::AllowOnce,
            reason: None,
        }
    })
    .await;
    assert_eq!(answers.len(), 1);
    assert_eq!(waiting.len(), 1);

    let needs_you = rig.seen.iter().any(|event| {
        matches!(event, BusEvent::Session(session)
            if session.agent_status == AgentStatus::NeedsYou
                && session.attention.as_deref().is_some_and(|text| text.starts_with("Allow Bash: echo usta-probe")))
    });
    assert!(needs_you);

    let rows = rig.rows();
    let kinds: Vec<TraceKind> = rows.iter().map(|row| row.kind).collect();
    assert_eq!(
        kinds,
        [
            TraceKind::Prompt,
            TraceKind::Command,
            TraceKind::Permission,
            TraceKind::Message
        ]
    );
    let TracePayload::Command {
        command, exit_code, ..
    } = &rows[1].payload
    else {
        panic!("a shell call is a command row");
    };
    assert!(command.starts_with("echo usta-probe > "));
    assert_eq!(*exit_code, Some(0));
    assert!(!rows[1].is_running());
    assert_eq!(rows[3].summary, "done");

    let last = rig.latest_session();
    assert_eq!(last.agent_status, AgentStatus::Idle);
    assert_eq!(last.activity.as_deref(), Some("done"));
    assert_eq!(last.diff, DiffStat::default());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_prompt_answered_in_the_terminal_closes_its_card() {
    let mut rig = rig().await;
    let steps = fixture("bash.jsonl");
    let ask = steps.iter().find(|step| step.route == "ask").unwrap();
    let ran = steps
        .iter()
        .find(|step| step.event == "PostToolUse")
        .unwrap();

    let held = rig.open(&rig.path(ask), &ask.body.to_string()).await;
    let card = rig.until("the permission card", pending_card).await;
    drop(held);
    let closed = rig
        .until("the card to close", |event| match event {
            BusEvent::Trace(trace) => match &trace.payload {
                TracePayload::Permission {
                    request_id,
                    decision: Some(decision),
                    ..
                } if *request_id == card => Some(*decision),
                _ => None,
            },
            _ => None,
        })
        .await;
    assert_eq!(closed, PermissionDecision::Cancelled);

    assert_eq!(rig.send(&rig.path(ran), &ran.body.to_string()).await.0, 204);
    let refined = rig
        .until("the card to learn what happened", |event| match event {
            BusEvent::Trace(trace) => match &trace.payload {
                TracePayload::Permission {
                    request_id,
                    decision: Some(PermissionDecision::AllowOnce),
                    ..
                } if *request_id == card => Some(()),
                _ => None,
            },
            _ => None,
        })
        .await;
    assert_eq!(refined, ());
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_requests_with_the_token_and_a_known_session_are_heard() {
    let mut rig = rig().await;
    let prompt = fixture("bash.jsonl")
        .into_iter()
        .find(|step| step.event == "UserPromptSubmit")
        .unwrap();
    let (port, body) = (rig.bridge.port(), prompt.body.to_string());
    let path = "/notify/UserPromptSubmit";
    let known = rig.session.id.to_string();
    let stranger = ade_core::SessionId::new().to_string();
    let token = rig.bridge.token().to_owned();

    let attempts = [
        (None, Some(known.as_str()), 401),
        (Some("not-the-token"), Some(known.as_str()), 401),
        (Some(token.as_str()), None, 204),
        (Some(token.as_str()), Some("not-an-id"), 204),
        (Some(token.as_str()), Some(stranger.as_str()), 204),
    ];
    for (token, session, expected) in attempts {
        let (status, _) = support::post(port, path, token, session, &body).await;
        assert_eq!(status, expected);
    }
    let (status, _) = support::post(port, path, Some(&token), Some(&known), "{not json").await;
    assert_eq!(status, 400);
    rig.quiet().await;
    assert!(rig.rows().is_empty());

    assert_eq!(rig.send(path, &body).await.0, 204);
    rig.quiet().await;
    assert_eq!(rig.rows().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mode_claude_code_did_not_take_is_said_out_loud() {
    let mut rig = rig().await;
    let prompt = fixture("bash.jsonl")
        .into_iter()
        .find(|step| step.event == "UserPromptSubmit")
        .unwrap();
    let mut body = prompt.body.clone();
    let path = "/notify/UserPromptSubmit";

    rig.bus.publish_reply(UserReply::PermissionMode {
        session_id: rig.session.id,
        mode: ade_core::PermissionMode::Plan,
    });
    rig.quiet().await;
    assert_eq!(
        rig.latest_session().permission_mode,
        ade_core::PermissionMode::Plan
    );

    body["permission_mode"] = "plan".into();
    assert_eq!(rig.send(path, &body.to_string()).await.0, 204);
    rig.quiet().await;
    assert!(rig.rows().iter().all(|row| row.kind != TraceKind::Error));

    rig.bus.publish_reply(UserReply::PermissionMode {
        session_id: rig.session.id,
        mode: ade_core::PermissionMode::Default,
    });
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_mode, None);
    body["permission_mode"] = "acceptEdits".into();
    assert_eq!(rig.send(path, &body.to_string()).await.0, 204);
    assert_eq!(rig.send(path, &body.to_string()).await.0, 204);
    rig.quiet().await;
    let surprises: Vec<String> = rig
        .rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Error)
        .map(|row| row.summary)
        .collect();
    assert_eq!(
        surprises,
        ["Claude Code is in Accept edits mode, not Default"]
    );
    let corrected = rig.latest_session();
    assert_eq!(
        corrected.permission_mode,
        ade_core::PermissionMode::AcceptEdits
    );
    assert_eq!(
        corrected.agent_mode,
        Some(ade_core::PermissionMode::AcceptEdits)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_recorded_question_goes_to_whoever_answers_first() {
    let mut rig = rig().await;
    let (session, mut asked) = (rig.session.id, 0);
    for step in fixture("questions.jsonl") {
        let is_question = step.route == "ask" && step.event == "PermissionRequest";
        if !is_question {
            assert!(matches!(
                rig.send(&rig.path(&step), &step.body.to_string()).await.0,
                200 | 204
            ));
            continue;
        }
        let request = rig.hold(&step.event, step.body.clone());
        let card = rig.until("the question", pending_card).await;
        asked += 1;
        if asked > 1 {
            request.abort();
            continue;
        }
        rig.bus.publish_reply(UserReply::Question {
            session_id: session,
            request_id: card,
            answer: QuestionAnswer::Chosen { index: 1 },
        });
        let (status, said) = request.await.unwrap();
        assert_eq!(status, 200);
        let said: Value = serde_json::from_str(&said).unwrap();
        let decision = &said["hookSpecificOutput"]["decision"];
        assert_eq!(decision["behavior"], "allow");
        assert_eq!(
            decision["updatedInput"]["answers"]["Tea or coffee?"],
            "Coffee"
        );
        assert!(decision["updatedInput"]["questions"].is_array());
    }
    rig.quiet().await;
    let answers: Vec<(Vec<String>, Option<QuestionAnswer>)> = rig
        .rows()
        .into_iter()
        .filter_map(|row| match row.payload {
            TracePayload::Question {
                options, answer, ..
            } => Some((options, answer)),
            _ => None,
        })
        .collect();
    let named = |options: &[&str]| options.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(
        answers,
        [
            (
                named(&["Tea", "Coffee"]),
                Some(QuestionAnswer::Chosen { index: 1 })
            ),
            (
                named(&["File", "Keychain", "Cloud"]),
                Some(QuestionAnswer::Chosen { index: 1 })
            ),
            (named(&["Oslo", "Riga"]), Some(QuestionAnswer::Skipped)),
        ]
    );
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Idle);
}
