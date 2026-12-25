use ade_core::{AgentStatus, Fact, Store, TaskSession, Toil, time, wish};
use ade_words::Told;
use chrono::TimeDelta;

fn session() -> TaskSession {
    let mut session = TaskSession::new("Sticky header", "Make it stick", "/work/atlas");
    session.agent_status = AgentStatus::Working;
    session
}

fn reading(file: &str) -> Told {
    Told::Reading {
        file: file.to_owned(),
    }
}

#[test]
fn a_step_has_a_beginning_and_an_end_and_then_the_agent_thinks() {
    let start = time::now();
    time::hold(start);
    let mut session = session();
    session.begins(reading("a.rs"));
    let doing = session.doing_at(start).unwrap();
    assert_eq!((doing.toil(), doing.is_open()), (Toil::Reads, true));

    let later = start + TimeDelta::seconds(70);
    assert_eq!(doing.lasts(later), TimeDelta::seconds(70));

    time::hold(later);
    session.step_is_over();
    let still = session.doing_at(later + TimeDelta::seconds(1)).unwrap();
    assert!(still.act.is(&reading("a.rs")), "one can read what it was");
    assert_eq!(
        still.lasts(later + TimeDelta::seconds(1)),
        TimeDelta::seconds(70)
    );
    let turns = still.turns_at().unwrap();
    let then = session.doing_at(turns).unwrap();
    assert!(then.act.is(&Told::Thinking));
    assert_eq!(then.since, Some(later));
}

#[test]
fn the_same_words_go_on_and_a_new_step_begins_anew() {
    let start = time::now();
    time::hold(start);
    let mut session = session();
    session.does(Told::SubagentsWorking { n: 2 });
    time::hold(start + TimeDelta::seconds(30));
    session.does(Told::SubagentsWorking { n: 2 });
    assert_eq!(session.doing().unwrap().since, Some(start));

    session.begins(Fact::Runs(wish::of("cargo test")));
    let first = session.doing().unwrap().since;
    time::hold(start + TimeDelta::seconds(60));
    session.begins(Fact::Runs(wish::of("cargo test")));
    assert!(session.doing().unwrap().since > first);
}

#[test]
fn silence_is_told_only_when_nothing_runs() {
    let now = time::now();
    let mut session = session();
    session.heard_at = Some(now - TimeDelta::minutes(6));
    session.begins(Fact::Runs(wish::of("cargo test")));
    assert_eq!(session.silent_for(now), None, "the tests may take long");
    session.does(Told::Thinking);
    assert_eq!(session.silent_for(now), Some(TimeDelta::minutes(6)));
    session.heard_at = Some(now - TimeDelta::minutes(2));
    assert_eq!(session.silent_for(now), None);
    session.heard_at = Some(now - TimeDelta::minutes(6));
    session.waits_for_subagents = true;
    assert_eq!(session.silent_for(now), None);
}

#[test]
fn what_came_to_rest_is_news_until_it_was_seen() {
    let start = time::now();
    time::hold(start);
    let mut session = session();
    session.may_have_come_to_rest(AgentStatus::Working);
    assert!(!session.has_news(), "it still works");
    session.agent_status = AgentStatus::ReadyForReview;
    session.may_have_come_to_rest(AgentStatus::Working);
    assert!(session.has_news());
    time::hold(start + TimeDelta::seconds(5));
    session.is_seen();
    assert!(!session.has_news());
    session.may_have_come_to_rest(AgentStatus::ReadyForReview);
    assert!(!session.has_news(), "a rest is counted once");
}

#[test]
fn seen_stays_seen_after_a_restart_and_a_late_word_of_the_engine_does_not_take_it_back() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("usta.db");
    let mut session = session();
    session.agent_status = AgentStatus::ReadyForReview;
    session.may_have_come_to_rest(AgentStatus::Working);
    let of_the_engine = session.clone();
    {
        let store = Store::open(&file).unwrap();
        store.upsert_session(&session).unwrap();
        session.is_seen();
        store.keep_marks(&session).unwrap();
        store.upsert_session(&of_the_engine).unwrap();
    }
    let store = Store::open(&file).unwrap();
    let kept = store.session(session.id).unwrap().unwrap();
    assert!(kept.rested_at.is_some() && kept.seen_at.is_some());
    assert!(!kept.has_news());

    let mut heard = of_the_engine;
    heard.keep_marks(&session);
    assert_eq!(heard.seen_at, session.seen_at);
    assert!(heard.has_marks());
}
