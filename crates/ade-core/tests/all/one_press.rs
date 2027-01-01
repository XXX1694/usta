use ade_core::one_press::{Answer, Asks, PLAN_TOOL};
use ade_core::{
    Asked, AskedKind, OnePress, PermissionDecision, PermissionMode, Picks, QuestionAnswer,
    SessionId, Settled, Stage, TraceEvent, TraceKind, TracePayload, UserReply,
};

fn card(payload: TracePayload) -> TraceEvent {
    let asks = TraceKind::Permission;
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", asks, "asks").with_payload(payload)
}

fn request(tool: &str, asked: Option<Asked>) -> TraceEvent {
    card(TracePayload::Permission {
        request_id: "r1".to_owned(),
        tool: tool.to_owned(),
        detail: asked
            .as_ref()
            .map_or("npm test", |asked| &asked.text)
            .to_owned(),
        asked,
        decision: None,
        settled: None,
    })
}

fn command(text: &str) -> Asked {
    Asked::new(AskedKind::Command, text)
}

fn question(options: &[&str], several: Option<Picks>, settled: Option<Settled>) -> TraceEvent {
    card(TracePayload::Question {
        request_id: "q1".to_owned(),
        question: " Which port? ".to_owned(),
        options: options.iter().map(|option| (*option).to_owned()).collect(),
        several,
        answer: None,
        about: Vec::new(),
        settled,
    })
}

#[test]
fn a_whole_command_that_can_be_undone_is_allowed_or_denied_with_one_press() {
    let asked = request("Bash", Some(command("  npm install left-pad\n")));
    let press = OnePress::of(&asked).unwrap();
    assert_eq!(press.session, asked.session_id);
    assert_eq!(press.request, "r1");
    assert_eq!(press.asks, Asks::Command("npm install left-pad".to_owned()));
    let answers = press.answers();
    let said: Vec<&Answer> = answers.iter().map(|(said, _)| said).collect();
    assert_eq!(said, [&Answer::Allow, &Answer::Deny]);
    let decisions = answers.iter().map(|(_, reply)| match reply {
        UserReply::Permission {
            session_id,
            request_id,
            decision,
            reason: None,
        } if *session_id == asked.session_id && request_id == "r1" => *decision,
        other => unreachable!("{other:?}"),
    });
    let decisions: Vec<PermissionDecision> = decisions.collect();
    assert_eq!(
        decisions,
        [PermissionDecision::AllowOnce, PermissionDecision::Deny]
    );
}

#[test]
fn what_the_chat_alone_may_answer_has_no_press() {
    let mut cut = command("npm test");
    cut.hidden = 1;
    let mut in_terminal = command("npm test");
    in_terminal.in_terminal = true;
    let refused: Vec<(&str, TraceEvent)> = vec![
        ("nobody read it whole", request("Bash", None)),
        ("a part of it is not shown", request("Bash", Some(cut))),
        ("the terminal asks", request("Bash", Some(in_terminal))),
        (
            "it has letters nobody sees",
            request("Bash", Some(command("npm test").noting("unseen letters"))),
        ),
        (
            "an edit",
            request("Edit", Some(Asked::new(AskedKind::Change, "-old\n+new"))),
        ),
        (
            "a plan",
            request(PLAN_TOOL, Some(Asked::new(AskedKind::Plan, "1. Ship"))),
        ),
        (
            "a plan that calls itself a command",
            request(PLAN_TOOL, Some(command("npm test"))),
        ),
        (
            "what cannot be undone",
            request("Bash", Some(command("rm -rf build"))),
        ),
        (
            "as an admin",
            request("Bash", Some(command("sudo npm install"))),
        ),
        ("no words at all", request("Bash", Some(command("  \n")))),
        (
            "a question with several answers",
            question(&["3000", "8080"], Some(Picks::default()), None),
        ),
        ("a question without answers", question(&[], None, None)),
        ("more answers than six", question(&["one"; 7], None, None)),
        (
            "answers nobody reads at a glance",
            question(&["long ".repeat(100).as_str()], None, None),
        ),
        (
            "a question shown in the terminal",
            question(&["3000", "8080"], None, Some(Settled::Elsewhere)),
        ),
    ];
    for (why, card) in &refused {
        assert_eq!(OnePress::of(card), None, "{why}");
    }
    let said = TraceEvent::new(
        SessionId::new(),
        Stage::Direct,
        "claude",
        TraceKind::Message,
        "",
    );
    assert_eq!(OnePress::of(&said), None, "no card");
}

#[test]
fn a_card_that_is_answered_has_no_press_any_more() {
    let open = request("Bash", Some(command("npm test")));
    assert!(OnePress::of(&open).is_some());
    let TracePayload::Permission {
        request_id,
        tool,
        detail,
        asked,
        ..
    } = open.payload.clone()
    else {
        unreachable!("a request was made");
    };
    let decided = open.clone().with_payload(TracePayload::Permission {
        request_id,
        tool,
        detail,
        asked,
        decision: Some(PermissionDecision::Deny),
        settled: None,
    });
    assert_eq!(OnePress::of(&decided), None);
    let asked = question(&["3000", "8080"], None, None);
    let TracePayload::Question {
        request_id,
        question,
        options,
        ..
    } = asked.payload.clone()
    else {
        unreachable!("a question was asked");
    };
    let chosen = asked.clone().with_payload(TracePayload::Question {
        request_id,
        question,
        options,
        several: None,
        answer: Some(QuestionAnswer::Chosen { index: 0 }),
        about: Vec::new(),
        settled: None,
    });
    assert!(OnePress::of(&asked).is_some());
    assert_eq!(OnePress::of(&chosen), None);
}

#[test]
fn a_question_is_answered_with_one_of_its_answers() {
    let asked = question(&["3000", "80\u{202e}80"], None, None);
    let press = OnePress::of(&asked).unwrap();
    let options = vec!["3000".to_owned(), "80⟨U+202E⟩80".to_owned()];
    assert_eq!(
        press.asks,
        Asks::Question {
            question: "Which port?".to_owned(),
            options: options.clone(),
        }
    );
    let answers = press.answers();
    let chosen = |index| UserReply::Question {
        session_id: asked.session_id,
        request_id: "q1".to_owned(),
        answer: QuestionAnswer::Chosen { index },
    };
    assert_eq!(
        answers,
        [
            (Answer::Option(options[0].clone()), chosen(0)),
            (Answer::Option(options[1].clone()), chosen(1)),
        ]
    );
    assert!(press.takes(&chosen(1)));
    assert!(!press.takes(&chosen(2)), "no such answer");
}

#[test]
fn only_the_answers_of_a_card_are_taken_for_it() {
    let asked = request("Bash", Some(command("npm test")));
    let press = OnePress::of(&asked).unwrap();
    let (session_id, request_id) = (asked.session_id, "r1".to_owned());
    let reply = |decision, reason: Option<&str>| UserReply::Permission {
        session_id,
        request_id: request_id.clone(),
        decision,
        reason: reason.map(str::to_owned),
    };
    assert!(press.takes(&reply(PermissionDecision::AllowOnce, None)));
    assert!(press.takes(&reply(PermissionDecision::Deny, None)));
    let not_taken = [
        reply(PermissionDecision::AllowAlways, None),
        reply(PermissionDecision::AllowAcceptingEdits, None),
        reply(PermissionDecision::AllowInAuto, None),
        reply(PermissionDecision::Cancelled, None),
        reply(PermissionDecision::NotAsked, None),
        reply(PermissionDecision::AllowOnce, Some("and go on")),
        reply(PermissionDecision::Deny, Some("do it another way")),
        UserReply::Permission {
            session_id: SessionId::new(),
            request_id: request_id.clone(),
            decision: PermissionDecision::AllowOnce,
            reason: None,
        },
        UserReply::Permission {
            session_id,
            request_id: "r2".to_owned(),
            decision: PermissionDecision::AllowOnce,
            reason: None,
        },
        UserReply::Question {
            session_id,
            request_id: request_id.clone(),
            answer: QuestionAnswer::Chosen { index: 0 },
        },
        UserReply::Question {
            session_id,
            request_id: request_id.clone(),
            answer: QuestionAnswer::Skipped,
        },
        UserReply::Several {
            session_id,
            request_id: request_id.clone(),
            picks: Picks::default(),
        },
        UserReply::PermissionMode {
            session_id,
            mode: PermissionMode::Auto,
        },
        UserReply::TrustsTheText { session_id },
        UserReply::AsksInTerminal { session_id },
        UserReply::AnsweredInTerminal { session_id },
    ];
    for reply in &not_taken {
        assert!(!press.takes(reply), "{reply:?}");
    }
    let asked = question(&["3000", "8080"], None, None);
    let press = OnePress::of(&asked).unwrap();
    let skipped = UserReply::Question {
        session_id: asked.session_id,
        request_id: "q1".to_owned(),
        answer: QuestionAnswer::Skipped,
    };
    assert!(!press.takes(&skipped), "a skipped question is no answer");
    let allowed = UserReply::Permission {
        session_id: asked.session_id,
        request_id: "q1".to_owned(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    };
    assert!(!press.takes(&allowed), "a question is not allowed");
}
