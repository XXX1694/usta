use ade_core::{BusEvent, BusRecv};

use super::*;
use crate::event::ToolCall;

const A: &str = "a0000000000000001";

fn with_a_subagent_at_work() -> (Live, EventBus) {
    let mut live = Live::new(TaskSession::new("New session", "", "/work/harbor"));
    live.crew.meet(A, Some("Explore"));
    live.busy(&Agent::Main, "Thinking");
    live.busy(&Agent::Sub(A.to_owned()), "Reading");
    live.end_turn("It is on it.");
    (live, EventBus::new(64))
}

fn after(live: &mut Live, silence: Duration, bus: &EventBus) -> (AgentStatus, String) {
    let now = live.stirred + silence;
    live.notice_silence(now, bus);
    let activity = live.session.activity.clone().unwrap_or_default();
    (live.session.agent_status, activity)
}

#[test]
fn a_subagent_nobody_hears_again_does_not_keep_the_session_working() {
    let (mut live, bus) = with_a_subagent_at_work();
    let almost = LONGEST_COMMAND - Duration::from_secs(1);
    assert_eq!(
        after(&mut live, almost, &bus),
        (AgentStatus::Working, "1 subagent working".to_owned())
    );
    assert_eq!(
        after(&mut live, LONGEST_COMMAND, &bus),
        (AgentStatus::Idle, "The subagents went quiet".to_owned())
    );
}

#[test]
fn a_report_that_never_comes_is_not_awaited_for_long() {
    let (mut live, bus) = with_a_subagent_at_work();
    live.subagent_stopped(&Agent::Sub(A.to_owned()), &bus);
    assert_eq!(
        after(&mut live, Duration::from_secs(60), &bus),
        (AgentStatus::Working, "A subagent reported back".to_owned())
    );
    assert_eq!(after(&mut live, REPORT_DUE, &bus).0, AgentStatus::Idle);
}

#[test]
fn a_compaction_that_never_ends_gives_the_session_back() {
    let (mut live, bus) = with_a_subagent_at_work();
    live.crew.dismissed();
    live.end_turn("Renamed.");
    live.compacting(ON_COMMAND);
    assert_eq!(
        after(&mut live, REPORT_DUE, &bus),
        (AgentStatus::Working, "Compacting context".to_owned())
    );
    assert_eq!(
        after(&mut live, LONGEST_COMMAND, &bus),
        (AgentStatus::Idle, "Renamed.".to_owned())
    );
}

#[test]
fn silence_ends_neither_a_turn_nor_a_question() {
    let (mut live, bus) = with_a_subagent_at_work();
    live.needs_you("The turn stopped");
    let long = LONGEST_COMMAND * 4;
    assert_eq!(after(&mut live, long, &bus).0, AgentStatus::NeedsYou);
    live.busy(&Agent::Main, "Thinking");
    assert_eq!(after(&mut live, long, &bus).0, AgentStatus::Working);
}

fn late_tool(live: &mut Live, bus: &EventBus) {
    let call = ToolCall {
        tool_name: "Bash".to_owned(),
        tool_input: serde_json::json!({ "command": "ls" }),
        tool_use_id: Some("toolu_late".to_owned()),
        ..ToolCall::default()
    };
    live.tool_started(&Agent::Main, &call, bus);
}

#[test]
fn a_tool_heard_after_the_turn_does_not_keep_the_session_working_for_ever() {
    let (mut live, bus) = with_a_subagent_at_work();
    live.crew.dismissed();
    live.end_turn("Renamed.");
    let mut rows = bus.subscribe();
    late_tool(&mut live, &bus);
    assert_eq!(live.session.agent_status, AgentStatus::Working);
    let almost = LONGEST_COMMAND - Duration::from_secs(1);
    assert_eq!(after(&mut live, almost, &bus).0, AgentStatus::Working);
    assert_eq!(
        after(&mut live, LONGEST_COMMAND, &bus),
        (AgentStatus::Idle, "The agent went quiet".to_owned())
    );
    let mut running = 0_i32;
    while let Some(BusRecv::Event(event)) = rows.try_recv() {
        if let BusEvent::Trace(row) = event {
            running += if row.is_running() { 1 } else { -1 };
        }
    }
    assert_eq!(running, 0);
}

#[test]
fn a_tool_of_an_announced_turn_may_take_as_long_as_it_likes() {
    let (mut live, bus) = with_a_subagent_at_work();
    live.busy(&Agent::Main, "Thinking");
    late_tool(&mut live, &bus);
    let long = LONGEST_COMMAND * 4;
    assert_eq!(after(&mut live, long, &bus).0, AgentStatus::Working);
}

#[test]
fn an_edit_from_the_window_leaves_the_fact_with_its_sentence() {
    let (mut live, bus) = with_a_subagent_at_work();
    let mut heard = live.session.clone();
    live.busy(&Agent::Main, Told::Working);
    live.needs_you(Told::HasAQuestion);
    heard.title = "A better title".to_owned();
    heard.does(Told::Resuming);
    heard.updated_at = live.session.updated_at + chrono::TimeDelta::seconds(1);
    live.learn(&heard, &bus);
    assert_eq!(live.session.title, "A better title");
    for (text, fact, told) in [
        (
            &live.session.activity,
            &live.session.activity_fact,
            Told::Working,
        ),
        (
            &live.session.attention,
            &live.session.attention_fact,
            Told::HasAQuestion,
        ),
    ] {
        assert_eq!(text.as_deref(), Some(told.in_english().as_str()));
        assert_eq!(fact, &Some(Fact::Told(told)));
    }
}
