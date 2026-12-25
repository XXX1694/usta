use std::path::PathBuf;

use ade_core::{
    AgentKind, AgentStatus, Cause, ContextUsage, DiffStat, Effort, Fact, GateStatus,
    PermissionMode, PlanUsage, ProjectId, SessionTask, Spent, Stage, TaskSession, Trouble, time,
};
use ade_words::Told;
use chrono::TimeDelta;
use gpui_kit::TestAppContext;

use super::still::{Who, watched};

macro_rules! each_word_of {
    ($session:expr; $($field:ident = $value:expr),* $(,)?) => {{
        let whole: TaskSession = $session;
        let TaskSession { id: _, updated_at: _, $($field: _),* } = &whole;
        [$((stringify!($field), TaskSession { $field: $value, ..whole.clone() })),*]
    }};
}

fn words(works: TaskSession) -> Vec<(&'static str, TaskSession)> {
    let later = Some(time::now() + TimeDelta::minutes(7));
    let earlier = Some(time::now() - TimeDelta::minutes(90));
    let said = |text: &str| Some(text.to_owned());
    let changed = DiffStat {
        added: 7,
        removed: 70,
        files: 9,
    };
    let context = ContextUsage {
        used_tokens: 9,
        window_tokens: 10,
    };
    let plan = PlanUsage {
        five_hour_percent: Some(90),
        weekly_percent: None,
        five_hour_resets_at: None,
        weekly_resets_at: None,
    };
    let spent = Spent {
        dollars: 4.2,
        ..Spent::default()
    };
    each_word_of!(works;
        project_id = Some(ProjectId::new()),
        agent = AgentKind::Codex,
        title = "The bill".to_owned(),
        prompt = "Count it anew".to_owned(),
        project_root = PathBuf::from("/work/quiet_app"),
        branch = said("task/dec-24-3f9a"),
        slot = None,
        stage = Stage::Reviewer,
        agent_status = AgentStatus::ReadyForReview,
        gate_status = GateStatus::Failed,
        permission_mode = PermissionMode::Plan,
        diff = changed,
        model = said("opus"),
        effort = Some(Effort::Max),
        orchestrates = true,
        team_by_size = true,
        activity = said("Running the tests"),
        activity_fact = Some(Fact::Told(Told::Thinking)),
        activity_since = earlier,
        activity_note = said("One more file"),
        attention = said("Wants a port"),
        attention_fact = Some(Fact::Told(Told::PlanReady)),
        trouble = Some(Trouble::new(Cause::Cut)),
        tasks = vec![SessionTask::new("Begin anew")],
        context = Some(context),
        plan = Some(plan),
        spent = Some(spent),
        agent_session = said("a-session"),
        transcript = Some(PathBuf::from("/work/transcript")),
        agent_mode = Some(PermissionMode::Plan),
        heard_at = earlier,
        cleared_at = later,
        turn_started_at = earlier,
        rested_at = later,
        seen_at = later,
        waits_for_subagents = true,
        commands_left_running = 2,
        given_title = said("What we owe"),
        titled_by_its_task = true,
        archived = true,
        created_at = time::now() - TimeDelta::minutes(200),
    )
    .into()
}

#[gpui_kit::test]
fn a_row_never_lags_behind_any_word_of_its_session(cx: &mut TestAppContext) {
    let mut home = watched(cx);
    home.stops_moving();
    let whole = home.of(Who::Works).clone();
    for (word, changed) in words(whole.clone()) {
        for told in [changed, whole.clone()] {
            home.rests(1);
            home.turns(Who::Works, |session| {
                let at = session.updated_at;
                *session = told;
                session.updated_at = at;
            });
            home.is_as_fresh_as_a_full_redraw(word);
        }
    }
}
