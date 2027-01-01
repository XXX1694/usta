use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, Cause, Limit, PermissionDecision, Picks, QuestionAnswer, Stage,
    TaskSession, TraceEvent, TraceKind, TracePayload, Trouble, UserReply, time,
};
use ade_host::{Roll, Waits};
use ade_ui::menu_bar::says::{Line, Press, Says, last_phrase};
use ade_ui::menu_bar::unseen::Drawn;
use chrono::TimeDelta;

pub fn session(title: &str, status: AgentStatus) -> Arc<TaskSession> {
    Arc::new(TaskSession::new(title, "", "/work/shop").with_agent_status(status))
}

fn request(of: &TaskSession, tool: &str, asked: Asked) -> Arc<TraceEvent> {
    let row = TraceEvent::new(of.id, Stage::Direct, "claude", TraceKind::Permission, "");
    Arc::new(row.with_payload(TracePayload::Permission {
        request_id: "r1".to_owned(),
        tool: tool.to_owned(),
        detail: asked.text.clone(),
        asked: Some(asked),
        decision: None,
        settled: None,
    }))
}

pub fn command(of: &TaskSession, text: &str) -> Arc<TraceEvent> {
    let mut asked = Asked::new(AskedKind::Command, text);
    asked.wish = Some(Box::new(ade_core::wish::of(text)));
    request(of, "Bash", asked)
}

fn question(of: &TaskSession, text: &str, options: &[&str], many: bool) -> Arc<TraceEvent> {
    let row = TraceEvent::new(of.id, Stage::Direct, "claude", TraceKind::Question, "");
    Arc::new(row.with_payload(TracePayload::Question {
        request_id: "q1".to_owned(),
        question: text.to_owned(),
        options: options.iter().map(|option| (*option).to_owned()).collect(),
        several: many.then(Picks::default),
        answer: None,
        about: Vec::new(),
        settled: None,
    }))
}

pub fn waits(session: &Arc<TaskSession>, card: Option<Arc<TraceEvent>>) -> Waits {
    Waits {
        session: Arc::clone(session),
        card,
    }
}

pub fn said(roll: &Roll) -> Says {
    Says::of(roll, time::now())
}

fn drawn(says: &Says) -> Vec<String> {
    let lines = says.lines.iter().map(Drawn::from);
    lines.map(|drawn| drawn.told()).collect()
}

pub fn one(works: usize, waits: Waits) -> Roll {
    Roll {
        works,
        waits: vec![waits],
        more: 0,
    }
}

pub fn replies(says: &Says) -> Vec<UserReply> {
    let presses = says.lines.iter().filter_map(|line| match line {
        Line::Words {
            press: Some(Press::Replies(reply)),
            ..
        } => Some(reply.clone()),
        _ => None,
    });
    presses.collect()
}

#[test]
fn with_nobody_at_work_the_sign_is_dark() {
    let says = said(&Roll::default());
    assert!(says.is_dark());
    assert_eq!(
        (says.count(), says.tip, says.lines),
        (String::new(), String::new(), vec![])
    );
}

#[test]
fn agents_that_only_work_are_counted_and_usta_can_be_opened() {
    let says = said(&Roll {
        works: 2,
        ..Roll::default()
    });
    assert_eq!(drawn(&says), ["  2 agents work", "---", "> Open Usta"]);
    assert_eq!(
        (says.count().as_str(), says.tip.as_str()),
        ("", "2 agents work")
    );
    assert_eq!(says.press(2), Some(&Press::Opens(None)));
    assert_eq!(says.press(0), None);
    let alone = said(&Roll {
        works: 1,
        ..Roll::default()
    });
    assert_eq!(drawn(&alone)[0], "  1 agent works");
}

#[test]
fn a_request_home_would_grant_is_read_whole_and_answered_in_one_press() {
    let totals = session("Totals", AgentStatus::NeedsYou);
    let card = command(&totals, "frobnicate --all");
    let says = said(&one(1, waits(&totals, Some(card))));
    assert_eq!(
        drawn(&says),
        [
            "  1 agent works",
            "---",
            "> Totals: Wants to run a command",
            "     frobnicate --all",
            ">    Allow",
            ">    Deny",
            "---",
            "> Open Usta",
        ]
    );
    assert_eq!(says.count(), "1");
    assert_eq!(says.tip, "1 agent works · 1 waits for you");
    assert_eq!(says.press(2), Some(&Press::Opens(Some(totals.id))));
    let reply = |decision| UserReply::Permission {
        session_id: totals.id,
        request_id: "r1".to_owned(),
        decision,
        reason: None,
    };
    assert_eq!(
        replies(&says),
        [
            reply(PermissionDecision::AllowOnce),
            reply(PermissionDecision::Deny)
        ]
    );
}

#[test]
fn what_home_sends_to_the_chat_is_only_opened_from_the_menu() {
    let totals = session("Totals", AgentStatus::NeedsYou);
    let asks = |card: Arc<TraceEvent>| said(&one(0, waits(&totals, Some(card))));
    for text in ["rm -rf build", "git push --force", "sudo npm install"] {
        let says = asks(command(&totals, text));
        assert_eq!(replies(&says), [], "{text}: {:?}", drawn(&says));
        assert_eq!(
            says.lines.len(),
            3,
            "{text}: its line, a rule and Open Usta"
        );
    }
    let change = request(&totals, "Edit", Asked::new(AskedKind::Change, "-old\n+new"));
    assert_eq!(replies(&asks(change)), []);
    let mut cut = Asked::new(AskedKind::Command, "npm test");
    cut.hidden = 1;
    assert_eq!(replies(&asks(request(&totals, "Bash", cut))), []);
    let plan = request(
        &totals,
        "ExitPlanMode",
        Asked::new(AskedKind::Command, "1. Do"),
    );
    let says = asks(plan);
    assert_eq!(drawn(&says)[0], "> Totals: Plan ready to read");
    assert_eq!(replies(&says), []);
}

#[test]
fn a_command_that_does_not_fit_three_lines_is_not_answered_in_the_menu() {
    let totals = session("Totals", AgentStatus::NeedsYou);
    let fits = format!("frobnicate {}", "--flag value ".repeat(14));
    let says = said(&one(0, waits(&totals, Some(command(&totals, &fits)))));
    let lines = drawn(&says);
    assert_eq!(replies(&says).len(), 2, "{lines:?}");
    assert!(lines[1..4].iter().all(|line| line.starts_with("     ")));
    assert!(
        lines.iter().all(|line| line.chars().count() <= 80),
        "{lines:?}"
    );
    let long = format!("frobnicate {}", "--flag value ".repeat(30));
    let says = said(&one(0, waits(&totals, Some(command(&totals, &long)))));
    assert_eq!(replies(&says), [], "nobody allows what is not read whole");
    let two = said(&one(
        0,
        waits(&totals, Some(command(&totals, "make\nmake install"))),
    ));
    assert_eq!(replies(&two), []);
}

#[test]
fn a_word_wider_than_a_line_of_the_menu_is_not_answered_there() {
    let totals = session("Totals", AgentStatus::NeedsYou);
    let asks = |card: Arc<TraceEvent>| said(&one(0, waits(&totals, Some(card))));
    let widest = format!("frobnicate{}", "e".repeat(62));
    let says = asks(command(&totals, &widest));
    assert_eq!(drawn(&says)[1], format!("     {widest}"));
    assert_eq!(replies(&says).len(), 2, "72 letters are one line");
    let wider = format!("{widest}e");
    let says = asks(command(&totals, &wider));
    let lines = drawn(&says);
    assert_eq!(
        replies(&says),
        [],
        "macOS would cut it, with Allow under it"
    );
    assert_eq!(
        lines,
        ["> Totals: Wants to run a command", "---", "> Open Usta"]
    );
    let beside = format!("frobnicate --all {wider}");
    assert_eq!(replies(&asks(command(&totals, &beside))), []);
    let port = "port".repeat(25);
    let card = question(&totals, "Which port?", &["3000", &port], false);
    let says = asks(card);
    assert_eq!(replies(&says), [], "{:?}", drawn(&says));
}

#[test]
fn a_question_with_fixed_answers_is_answered_and_one_with_several_is_not() {
    let totals = session("Totals", AgentStatus::NeedsYou);
    let card = question(&totals, "Which port?", &["3000", "8080"], false);
    let says = said(&one(0, waits(&totals, Some(card))));
    assert_eq!(
        drawn(&says),
        [
            "> Totals: Which port?",
            ">    3000",
            ">    8080",
            "---",
            "> Open Usta"
        ]
    );
    let chosen = |index| UserReply::Question {
        session_id: totals.id,
        request_id: "q1".to_owned(),
        answer: QuestionAnswer::Chosen { index },
    };
    assert_eq!(replies(&says), [chosen(0), chosen(1)]);
    let many = question(&totals, "Which ports?", &["3000", "8080"], true);
    let says = said(&one(0, waits(&totals, Some(many))));
    assert_eq!(drawn(&says)[0], "> Totals: Which ports?");
    assert_eq!(replies(&says), [], "one press would send one answer");
}

#[test]
fn a_long_question_shows_its_last_phrase_and_is_read_whole_before_an_answer() {
    let totals = session("Totals", AgentStatus::NeedsYou);
    let text = "The tests pass on the branch and the build is green. Two migrations are new \
                since yesterday. Shall I run them on the test database now?";
    let card = question(&totals, text, &["Yes", "No"], false);
    let says = said(&one(0, waits(&totals, Some(card))));
    let lines = drawn(&says);
    assert_eq!(
        lines[0],
        "> Totals: Shall I run them on the test database now?"
    );
    let whole: Vec<&str> = lines[1..3].iter().map(|line| line.trim()).collect();
    assert_eq!(whole.join(" "), text);
    assert_eq!(&lines[3..5], [">    Yes", ">    No"]);
    assert_eq!(last_phrase("One.  Two?\nThree!"), "One. Two? Three!");
    let endless = "word ".repeat(40);
    assert_eq!(last_phrase(&endless).chars().count(), 64);
    assert!(last_phrase(&endless).ends_with('…'));
}

#[test]
fn who_waits_without_a_card_says_what_it_said_or_that_it_needs_the_person() {
    let mut asks = TaskSession::new("Prices", "", "/work/shop");
    asks.agent_status = AgentStatus::NeedsYou;
    let plain = Arc::new(asks.clone());
    let says = said(&one(0, waits(&plain, None)));
    assert_eq!(drawn(&says)[0], "> Prices: Needs you");
    asks.attention = Some("Which currency should the totals use?".to_owned());
    let says = said(&one(0, waits(&Arc::new(asks), None)));
    assert_eq!(
        drawn(&says)[0],
        "> Prices: Which currency should the totals use?"
    );
    assert_eq!(replies(&says), []);
}

#[test]
fn who_only_waits_for_the_limit_is_named_and_not_counted_as_waiting_for_the_person() {
    let now = time::now();
    let mut rests = TaskSession::new("Prices", "", "/work/shop");
    rests.agent_status = AgentStatus::NeedsYou;
    let limit = Trouble::new(Cause::Limit(Limit::FiveHour));
    rests.trouble = Some(limit.resetting(Some(now + TimeDelta::minutes(90))));
    let says = Says::of(&one(0, waits(&Arc::new(rests.clone()), None)), now);
    let lines = drawn(&says);
    assert!(lines[0].starts_with("> Prices: "), "{lines:?}");
    assert!(
        !lines[0].ends_with("Needs you"),
        "it says when the limit resets"
    );
    assert_eq!((says.count().as_str(), says.tip.as_str()), ("", ""));
    assert!(!says.is_dark(), "the sign stays, without a number");
    let later = Says::of(
        &one(0, waits(&Arc::new(rests), None)),
        now + TimeDelta::minutes(91),
    );
    assert_eq!(
        later.count(),
        "1",
        "the limit is back and the person is needed"
    );
}

#[test]
fn several_wait_in_their_order_and_the_rest_is_counted() {
    let names = [
        "Totals",
        "Prices",
        "A session with a very long name of its own",
    ];
    let sessions = names.map(|name| session(name, AgentStatus::NeedsYou));
    let roll = Roll {
        works: 3,
        waits: sessions.iter().map(|it| waits(it, None)).collect(),
        more: 2,
    };
    let says = said(&roll);
    assert_eq!(
        drawn(&says),
        [
            "  3 agents work",
            "---",
            "> Totals: Needs you",
            "> Prices: Needs you",
            "> A session with a very long…: Needs you",
            "> And 2 more wait",
            "---",
            "> Open Usta",
        ]
    );
    assert_eq!(says.count(), "5");
    assert_eq!(says.tip, "3 agents work · 5 wait for you");
    assert_eq!(says.press(5), Some(&Press::Opens(None)));
}
