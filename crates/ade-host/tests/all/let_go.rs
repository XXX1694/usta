use ade_core::{
    AfterRule, AgentStatus, Cause, QueueDo, QueueDraft, QueueStep, SessionId, Store, TaskAfter,
    TaskPlace, TaskSession, VariantGroup, VariantsDo, time,
};
use ade_host::wire::{End, ToHost, ToWindow, When};
use chrono::TimeDelta;

use crate::own_process::ran_in_its_own_process;
use crate::stopped::comes;
use crate::variants::{is_judged, ways};
use crate::yard::Yard;

fn known(yard: &Yard, session: SessionId) -> TaskSession {
    let store = Store::open(&yard.at("usta.db")).unwrap();
    store.session(session).unwrap().unwrap()
}

fn is_only_ready(yard: &Yard, session: SessionId) -> bool {
    let known = known(yard, session);
    known.was_let_go() && known.trouble.is_none() && known.attention.is_none()
}

async fn is_done(yard: &mut Yard, text: &str) -> SessionId {
    let draft = yard.draft(text);
    let id = yard.adds(draft).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    done.session_id.unwrap()
}

async fn ends_of(yard: &mut Yard, count: usize) -> Vec<End> {
    let mut ends = Vec::new();
    while ends.len() < count {
        if let ToWindow::Exited(_, end) = yard.window.hears().await {
            ends.push(end);
        }
    }
    ends
}

#[tokio::test(flavor = "multi_thread")]
async fn who_is_done_is_let_go_and_is_only_ready_in_the_morning() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let mut sessions = Vec::new();
    for text in ["plain work", "it hangs up on its own"] {
        let session = is_done(&mut yard, text).await;
        let agent = yard.terminal_of(session).await.unwrap();
        yard.window.attaches(agent).await;
        sessions.push(session);
    }
    time::goes_ahead_for_all(TimeDelta::minutes(5));
    let ends = ends_of(&mut yard, 2).await;
    assert!(ends.iter().all(|end| end.by_usta), "{ends:?}");
    for session in &sessions {
        comes("the session to be ready", || is_only_ready(&yard, *session)).await;
    }
    let yard = yard.begins_anew().await;
    for session in sessions {
        let kept = known(&yard, session);
        assert!(is_only_ready(&yard, session), "{kept:?}");
        assert_eq!(kept.agent_status, AgentStatus::Done);
        assert!(kept.agent_session.is_some(), "a message brings it back");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn who_gives_the_copy_to_the_next_task_is_ready_and_did_not_fall() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one")).await;
    let done = yard.is_in(first, QueueStep::Done).await;
    let session = done.session_id.unwrap();
    let agent = yard.terminal_of(session).await.unwrap();
    yard.window.attaches(agent).await;
    let next = QueueDraft {
        place: TaskPlace::SameCopy(first),
        after: TaskAfter::Task(first, AfterRule::Good),
        ..yard.draft("two")
    };
    yard.asks(QueueDo::Add(next)).await;
    let ends = ends_of(&mut yard, 1).await;
    assert!(ends[0].by_usta, "{ends:?}");
    comes("the first to be ready", || is_only_ready(&yard, session)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_stops_lets_go_of_who_is_done_and_cuts_who_works() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let done = is_done(&mut yard, "plain work").await;
    let works = yard.adds(yard.draft("it broods")).await;
    let works = yard.is_in(works, QueueStep::Working).await;
    let works = works.session_id.unwrap();
    for session in [done, works] {
        let agent = yard.terminal_of(session).await.unwrap();
        yard.window.attaches(agent).await;
    }
    yard.window.says(ToHost::Stop(When::Now)).await;
    let ends = ends_of(&mut yard, 2).await;
    assert!(ends.iter().all(|end| end.by_usta), "{ends:?}");
    comes("the first to be ready", || is_only_ready(&yard, done)).await;
    comes("the second to be cut", || {
        let trouble = known(&yard, works).trouble;
        trouble.is_some_and(|trouble| trouble.cause == Cause::Cut)
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn who_is_done_stays_ready_when_its_agent_is_ended_from_outside() {
    let mut yard = Yard::opens().await;
    let done = is_done(&mut yard, "it is ended from outside").await;
    let agent = yard.terminal_of(done).await.unwrap();
    yard.window.attaches(agent).await;
    std::fs::write(yard.at("ends"), "").unwrap();
    let ends = ends_of(&mut yard, 1).await;
    assert!(!ends[0].by_usta, "{ends:?}");
    comes("the task to be ready", || is_only_ready(&yard, done)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_way_the_person_did_not_take_is_over_and_not_ready() {
    let mut yard = Yard::opens().await;
    let draft = ways(&yard, "Fix the total", &["", "Keep the names"]);
    yard.tries(draft).await;
    let ready = yard.until_ways("both to end", is_judged).await;
    let take = VariantsDo::Take {
        group: ready.id,
        no: 1,
    };
    yard.asks(QueueDo::Variants(take)).await;
    let is_taken = |group: &VariantGroup| group.chosen == Some(1);
    yard.until_ways("the first to be taken", is_taken).await;
    let other = ready.variant(2).unwrap().session;
    comes("the other to be over", || {
        let known = known(&yard, other);
        !known.is_active() && !known.was_let_go() && known.trouble.is_none()
    })
    .await;
}
