use ade_core::{
    Limit, PermissionDecision, ProjectId, QuestionAnswer, QueueDraft, Stage, TraceKind, time,
};

use super::*;

fn task(step: QueueStep) -> QueuedTask {
    let mut task = QueuedTask::new(QueueDraft::new(ProjectId::new(), "Fix"), 0, time::now());
    task.step = step;
    let has_begun = !matches!(step, QueueStep::Waiting | QueueStep::Starting);
    task.started_at = has_begun.then(time::now);
    task
}

fn session(status: AgentStatus, gate: GateStatus) -> TaskSession {
    let mut session = TaskSession::new("Fix", "Fix it", "/work/shop");
    session.agent_status = status;
    session.gate_status = gate;
    session.rested_at = Some(time::now());
    session
}

fn card(session: &TaskSession, payload: TracePayload) -> TraceEvent {
    let kind = TraceKind::Permission;
    TraceEvent::new(session.id, Stage::Direct, "claude", kind, "").with_payload(payload)
}

fn permission(tool: &str, decision: Option<PermissionDecision>) -> TracePayload {
    TracePayload::Permission {
        request_id: "r".to_owned(),
        tool: tool.to_owned(),
        detail: String::new(),
        asked: None,
        decision,
        settled: None,
    }
}

fn question(answer: Option<QuestionAnswer>) -> TracePayload {
    TracePayload::Question {
        request_id: "q".to_owned(),
        question: "Which?".to_owned(),
        options: Vec::new(),
        about: Vec::new(),
        several: None,
        answer,
        settled: None,
    }
}

fn sees<'a>(session: &'a TaskSession) -> Sight<'a> {
    Sight {
        session,
        card: None,
        last_said: None,
        shows_a_menu: false,
        greeting: None,
        plan: &[],
        heard: session.rested_at,
        now: time::now(),
    }
}

#[test]
fn a_card_says_what_the_agent_waits_for() {
    let asking = session(AgentStatus::NeedsYou, GateStatus::NotRun);
    for (payload, why) in [
        (permission("Bash", None), QueueReason::Permission),
        (permission(PLAN_TOOL, None), QueueReason::Plan),
        (question(None), QueueReason::Question),
    ] {
        let card = card(&asking, payload);
        let sight = Sight {
            card: Some(&card),
            ..sees(&asking)
        };
        let news = sight.news(&task(QueueStep::Working));
        assert_eq!(news, Some(QueueNews::Asks(why)));
    }
    let news = sees(&asking).news(&task(QueueStep::Working));
    assert_eq!(news, Some(QueueNews::Asks(QueueReason::Terminal)));
}

#[test]
fn a_menu_before_the_first_word_is_about_trust_or_signing_in() {
    let quiet = session(AgentStatus::Idle, GateStatus::NotRun);
    for (greeting, why) in [
        (Greeting::Trust, QueueReason::Trust),
        (Greeting::FirstSetup, QueueReason::SignIn),
    ] {
        let sight = Sight {
            shows_a_menu: true,
            greeting: Some(greeting),
            ..sees(&quiet)
        };
        let news = sight.news(&task(QueueStep::Starting));
        assert_eq!(news, Some(QueueNews::Asks(why)));
    }
    let mut asked = task(QueueStep::Asked);
    asked.started_at = None;
    assert_eq!(sees(&quiet).news(&asked), Some(QueueNews::Answered));
    assert_eq!(sees(&quiet).news(&task(QueueStep::Starting)), None);
}

#[test]
fn a_turn_ends_with_checks_or_without_and_not_while_helpers_work() {
    let ended = |has_checks, asks_in_words| {
        Some(QueueNews::TurnEnded {
            has_checks,
            asks_in_words,
        })
    };
    let working = task(QueueStep::Working);
    let idle = session(AgentStatus::Idle, GateStatus::NotRun);
    let sight = Sight {
        last_said: Some("Shall I push it?**"),
        ..sees(&idle)
    };
    assert_eq!(sight.news(&working), ended(false, true));
    let checked = session(AgentStatus::Working, GateStatus::Running);
    assert_eq!(sees(&checked).news(&working), ended(true, false));
    let mut waits = idle.clone();
    waits.waits_for_subagents = true;
    assert_eq!(sees(&waits).news(&working), None);
    let at_work = session(AgentStatus::Working, GateStatus::NotRun);
    assert_eq!(sees(&at_work).news(&working), None);
}

#[test]
fn a_turn_the_person_stopped_is_not_its_end() {
    let mut rests = session(AgentStatus::Idle, GateStatus::NotRun);
    rests.stopped_at = rests.rested_at;
    rests.commands_left_running = 1;
    let mut helped = session(AgentStatus::Working, GateStatus::NotRun);
    helped.stopped_at = helped.rested_at;
    helped.waits_for_subagents = true;
    let interrupted = Some(QueueNews::Interrupted);
    for stopped in [&rests, &helped] {
        for step in [QueueStep::Working, QueueStep::Asked, QueueStep::Checking] {
            assert_eq!(sees(stopped).news(&task(step)), interrupted, "{step:?}");
        }
    }
    let of_an_earlier_turn = Sight {
        heard: rests.rested_at.map(|at| at + A_MINUTE),
        ..sees(&rests)
    };
    assert_eq!(of_an_earlier_turn.news(&task(QueueStep::Working)), None);
}

#[test]
fn who_was_stopped_waits_until_the_person_writes() {
    let mut waits = task(QueueStep::Asked);
    waits.reason = Some(QueueReason::Person);
    let mut stopped = session(AgentStatus::Idle, GateStatus::NotRun);
    stopped.turn_started_at = Some(waits.changed_at - A_MINUTE);
    stopped.stopped_at = stopped.rested_at;
    assert_eq!(sees(&stopped).news(&waits), None, "it is known already");
    let mut by_itself = stopped.clone();
    by_itself.agent_status = AgentStatus::Working;
    assert_eq!(sees(&by_itself).news(&waits), None, "a helper reported");

    let mut back = stopped.clone();
    back.stopped_at = None;
    assert_eq!(sees(&back).news(&waits), None, "it came back and is silent");
    let mut written_to = back.clone();
    written_to.agent_status = AgentStatus::Working;
    let answered = Some(QueueNews::Answered);
    assert_eq!(sees(&written_to).news(&waits), answered);
    back.turn_started_at = Some(waits.changed_at + TimeDelta::seconds(1));
    let ended = sees(&back).news(&waits);
    assert!(
        matches!(ended, Some(QueueNews::TurnEnded { .. })),
        "{ended:?}"
    );
}

#[test]
fn a_rest_from_before_the_message_is_not_the_end_of_its_turn() {
    let idle = session(AgentStatus::Idle, GateStatus::NotRun);
    let working = task(QueueStep::Working);
    let heard_later = Sight {
        heard: idle.rested_at.map(|at| at + A_MINUTE),
        ..sees(&idle)
    };
    assert_eq!(heard_later.news(&working), None);
    let not_heard = Sight {
        heard: None,
        ..sees(&idle)
    };
    assert_eq!(not_heard.news(&working), None);
}

#[test]
fn checks_pass_fail_or_send_the_agent_back() {
    let checking = task(QueueStep::Checking);
    let news = |status, gate| sees(&session(status, gate)).news(&checking);
    assert_eq!(news(AgentStatus::Working, GateStatus::Running), None);
    assert_eq!(
        news(AgentStatus::Working, GateStatus::Failed),
        Some(QueueNews::SentBack)
    );
    assert!(matches!(
        news(AgentStatus::ReadyForReview, GateStatus::Passed),
        Some(QueueNews::Passed { .. })
    ));
    assert!(matches!(
        news(AgentStatus::GateFailed, GateStatus::Failed),
        Some(QueueNews::DidNotPass(_))
    ));
}

#[test]
fn a_turn_that_was_checked_meanwhile_still_goes_by_its_checks() {
    let working = task(QueueStep::Working);
    let ended = Some(QueueNews::TurnEnded {
        has_checks: true,
        asks_in_words: false,
    });
    for (status, gate) in [
        (AgentStatus::GateFailed, GateStatus::Failed),
        (AgentStatus::ReadyForReview, GateStatus::Passed),
    ] {
        assert_eq!(sees(&session(status, gate)).news(&working), ended);
    }
    let fixing = session(AgentStatus::Working, GateStatus::Failed);
    assert_eq!(sees(&fixing).news(&working), None, "it mends what failed");
}

#[test]
fn checks_that_could_not_run_are_not_checks_that_failed() {
    let mut stuck = session(AgentStatus::GateFailed, GateStatus::Failed);
    let told = Told::ChecksCouldNotRun {
        reasons: "tests is not there".to_owned(),
    };
    stuck.asks_for(told);
    let news = sees(&stuck).news(&task(QueueStep::Checking));
    assert!(
        matches!(news, Some(QueueNews::ChecksDidNotRun(_))),
        "{news:?}"
    );
}

#[test]
fn a_trouble_counts_once_and_an_old_one_not_at_all() {
    let mut fallen = session(AgentStatus::Failed, GateStatus::NotRun);
    fallen.trouble = Some(Trouble::new(Cause::ServerFault));
    let mut working = task(QueueStep::Working);
    working.changed_at -= A_MINUTE;
    let fell = Some(QueueNews::Fell(Cause::ServerFault));
    assert_eq!(sees(&fallen).news(&working), fell);
    working.changed_at += A_MINUTE + A_MINUTE;
    assert_eq!(sees(&fallen).news(&working), None);
}

#[test]
fn a_limit_is_waited_for_until_the_last_empty_window_is_reset() {
    let now = time::now();
    let hours = |hours| Some(now + TimeDelta::hours(hours));
    let window = |window, used, resets_at| PlanSeen {
        window,
        used,
        resets_at,
        seen_at: now,
    };
    let trouble = Trouble::new(Cause::Limit(Limit::FiveHour)).resetting(hours(2));
    let plan = [
        window(PlanWindow::FiveHour, 100, hours(2)),
        window(PlanWindow::Weekly, 100, hours(30)),
    ];
    let at = |trouble: &Trouble, plan: &[PlanSeen], resets| goes_on_at(trouble, plan, resets, now);
    assert_eq!(
        at(&trouble, &plan, 0),
        now + TimeDelta::hours(30) + A_MINUTE
    );
    assert_eq!(at(&trouble, &[], 0), now + TimeDelta::hours(2) + A_MINUTE);
    let unnamed = Trouble::new(Cause::Limit(Limit::Unnamed));
    let half = [window(PlanWindow::FiveHour, 60, hours(3))];
    assert_eq!(at(&unnamed, &half, 0), now + TimeDelta::hours(3) + A_MINUTE);
    let tries: Vec<i64> = (0..6)
        .map(|resets| (at(&unnamed, &[], resets) - now).num_minutes())
        .collect();
    assert_eq!(tries, [30, 60, 120, 300, 300, 300]);
}

#[test]
fn checks_nobody_waits_for_any_more_are_told_a_moment_later() {
    let left = session(AgentStatus::Idle, GateStatus::NotRun);
    let checking = task(QueueStep::Checking);
    assert_eq!(
        sees(&left).news(&checking),
        None,
        "its agent may be gone, that is told first"
    );
    let later = Sight {
        now: time::now() + TimeDelta::seconds(6),
        ..sees(&left)
    };
    let news = later.news(&checking);
    assert!(
        matches!(news, Some(QueueNews::ChecksDidNotRun(_))),
        "{news:?}"
    );
}

#[test]
fn who_went_on_without_us_is_not_told_to_go_on() {
    let task = task(QueueStep::Limited);
    let mut session = session(AgentStatus::Working, GateStatus::NotRun);
    session.turn_started_at = Some(task.changed_at - TimeDelta::minutes(9));
    assert_eq!(sees(&session).news(&task), None, "the turn that was cut");
    session.does(Told::GoesOnAfterTheLimit);
    let heard = Some(QueueNews::Heard);
    assert_eq!(sees(&session).news(&task), heard, "Claude Code by itself");
    session.does(Told::Resuming);
    session.turn_started_at = Some(task.changed_at + TimeDelta::seconds(1));
    assert_eq!(sees(&session).news(&task), heard, "the person wrote");
    session.agent_status = AgentStatus::Idle;
    assert_eq!(sees(&session).news(&task), None);
}

#[test]
fn a_command_that_goes_on_holds_the_end_but_not_for_ever() {
    let mut idle = session(AgentStatus::Idle, GateStatus::NotRun);
    idle.commands_left_running = 1;
    let mut passed = session(AgentStatus::ReadyForReview, GateStatus::Passed);
    passed.commands_left_running = 1;
    let (working, checking) = (task(QueueStep::Working), task(QueueStep::Checking));
    for (minutes, is_over) in [(0, false), (29, false), (30, true)] {
        let later = |session| {
            let mut sight = sees(session);
            sight.now += TimeDelta::minutes(minutes);
            sight
        };
        assert_eq!(later(&idle).news(&working).is_some(), is_over, "{minutes}");
        assert_eq!(later(&passed).news(&checking).is_some(), is_over);
    }
}
