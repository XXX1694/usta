use std::collections::BTreeSet;
use std::path::PathBuf;

use ade_core::forge::Repo;
use ade_core::strangers::Strangers;
use ade_core::{
    AgentKind, AgentStatus, Cause, ContextUsage, DiffStat, Effort, Fact, GateStatus, OnThePhone,
    PermissionMode, PlanUsage, ProjectId, SessionTask, Spent, Stage, TaskSession, Trouble, time,
};
use ade_words::Told;
use chrono::TimeDelta;
use gpui_kit::TestAppContext;

use super::watched::{Who, watched};

const ITS_OWN: [&str; 2] = ["id", "updated_at"];

macro_rules! each_word_of {
    ($session:expr; $($field:ident = $value:expr),* $(,)?) => {
        vec![$({
            let mut session: TaskSession = $session.clone();
            session.$field = $value;
            (stringify!($field), session)
        }),*]
    };
}

fn words(works: &TaskSession) -> Vec<(&'static str, TaskSession)> {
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
        pr = Repo::at("git@github.com:harbor/app.git").map(|repo| repo.pr(42)),
        counts_from = earlier,
        strangers = Some(Strangers::default()),
        phone = OnThePhone { wanted: Some(true), seen_at: later, ..OnThePhone::default() },
        created_at = time::now() - TimeDelta::minutes(200),
    )
}

fn written(session: &TaskSession) -> Vec<String> {
    let written = serde_json::to_value(session).unwrap();
    let words = written.as_object().unwrap().keys();
    words.cloned().collect()
}

#[gpui_kit::test]
fn a_row_never_lags_behind_any_word_of_its_session(cx: &mut TestAppContext) {
    let mut home = watched(cx);
    home.stops_moving();
    let whole = home.of(Who::Works).clone();
    let words = words(&whole);
    let named: BTreeSet<&str> = words.iter().map(|(word, _)| *word).chain(ITS_OWN).collect();
    let all = words.iter().flat_map(|(_, session)| written(session));
    let forgotten: BTreeSet<String> = all.filter(|word| !named.contains(&**word)).collect();
    assert!(forgotten.is_empty(), "nothing changes {forgotten:?}");

    for (word, changed) in words {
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
