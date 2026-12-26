use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    AfterRule, AgentKind, AgentStatus, BusEvent, QueueDo, QueueDraft, QueueReason, QueueStep,
    QueueTaskId, QueuedTask, SessionChange, SessionId, Store, TaskAfter, TaskCheck, TaskSession,
    TerminalId, VariantGroup, VariantsDo, time,
};
use ade_host::Letters;
use ade_host::launch::From;
use ade_host::wire::{Spawn, ToHost};
use ade_terminal::SpawnOptions;
use ade_words::Told;
use chrono::TimeDelta;

use crate::own_process::ran_in_its_own_process;
use crate::variants::{folder_of, is_judged, steps, ways};
use crate::window::PATIENCE;
use crate::yard::{Yard, outfit};

const A_FEW_ROUNDS: Duration = Duration::from_secs(5);

pub async fn comes(what: &str, is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < PATIENCE, "{what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

impl Yard {
    async fn is_stopped_by_the_person(&mut self, id: QueueTaskId) -> QueuedTask {
        fs::write(self.at("stop"), "").unwrap();
        let by_the_person =
            |task: &QueuedTask| task.id == id && task.reason == Some(QueueReason::Person);
        let stopped = self.until("the task to wait for the person", by_the_person);
        let stopped = stopped.await;
        assert_eq!(stopped.step, QueueStep::Asked);
        stopped
    }

    async fn agent_of(&self, session: SessionId) -> TerminalId {
        let begun = Instant::now();
        loop {
            if let Some(terminal) = self.terminal_of(session).await {
                return terminal;
            }
            assert!(begun.elapsed() < PATIENCE, "its agent does not come");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    async fn is_told_by_the_person(&mut self, terminal: TerminalId, words: &str) {
        let typed = format!("{words}\r").into_bytes();
        self.window.says(ToHost::Input(terminal, typed)).await;
    }

    pub async fn opens_the_chat_of(&mut self, session: &TaskSession) -> TerminalId {
        let before = self.read("started").lines().count();
        let conversation = session.agent_session.clone().unwrap();
        let kit = outfit(self.house.folder.path()).kit;
        let options = SpawnOptions::new(kit.resumes(session, &conversation).unwrap())
            .in_directory(&session.project_root)
            .with_env(ade_bridge::SESSION_VARIABLE, session.id.to_string());
        let about = From::Agent(AgentKind::Claude, Some(conversation)).about(&options);
        let agent = TerminalId::new();
        let spawn = Spawn::of(agent, Some(session.id), &options).about(about);
        self.window.says(ToHost::Spawn(spawn)).await;
        let agents = || self.read("started").lines().count();
        comes("the agent of the window", || agents() == before + 1).await;
        agent
    }

    pub async fn begins_anew(self) -> Self {
        let shop = self.shop.clone();
        drop(self.window);
        let folder = self.house.stops().await;
        Self::over(folder, shop).await
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_stopped_in_its_chat_waits_and_the_next_one_does_not_begin() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one wanders")).await;
    let after = QueueDraft {
        after: TaskAfter::Task(first, AfterRule::Any),
        ..yard.draft("two")
    };
    let second = yard.adds(after).await;
    yard.is_in(first, QueueStep::Working).await;
    let stopped = yard.is_stopped_by_the_person(first).await;
    time::goes_ahead_for_all(TimeDelta::minutes(5));
    tokio::time::sleep(A_FEW_ROUNDS).await;
    let agent = yard.terminal_of(stopped.session_id.unwrap()).await;
    let agent = agent.expect("its agent is not let go");
    assert_eq!(yard.read("heard"), "one wanders\n", "nobody is told a word");
    assert_eq!(yard.read("started").lines().count(), 1, "nobody begins");

    yard.is_told_by_the_person(agent, "go on with the total")
        .await;
    yard.is_in(first, QueueStep::Done).await;
    yard.is_in(second, QueueStep::Done).await;
    let heard = yard.read("heard");
    assert_eq!(heard, "one wanders\ngo on with the total\ntwo\n");
    let steps = yard.steps_of(first);
    let after_the_stop = [QueueStep::Asked, QueueStep::Working, QueueStep::Done];
    assert!(steps.ends_with(&after_the_stop), "{steps:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_closed_in_the_terminal_is_no_end_either() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one doubts")).await;
    let asked = yard.is_in(id, QueueStep::Asked).await;
    assert_eq!(asked.reason, Some(QueueReason::Permission));
    yard.is_stopped_by_the_person(id).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let kept = store.queue().unwrap().remove(0);
    assert!(kept.was_interrupted(), "{kept:?}");
    assert_eq!(yard.read("heard"), "one doubts\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_beside_a_helper_stays_a_stop_when_the_helper_has_reported() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one delegates")).await;
    let after = QueueDraft {
        after: TaskAfter::Task(first, AfterRule::Any),
        ..yard.draft("two")
    };
    let second = yard.adds(after).await;
    yard.is_in(first, QueueStep::Working).await;
    let stopped = yard.is_stopped_by_the_person(first).await;
    fs::write(yard.at("helped"), "").unwrap();
    comes("the helper to report", || {
        yard.read("said").contains("Stop is answered")
    })
    .await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let mut kept = store.queue().unwrap().into_iter();
    let kept = kept.find(|task| task.id == first).unwrap();
    assert!(kept.was_interrupted(), "{kept:?}");
    assert_eq!(yard.read("started").lines().count(), 1, "nobody begins");

    let agent = yard.agent_of(stopped.session_id.unwrap()).await;
    yard.is_told_by_the_person(agent, "go on with the total")
        .await;
    yard.is_in(first, QueueStep::Done).await;
    yard.is_in(second, QueueStep::Done).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_the_person_chose_does_not_fail_because_of_a_stop() {
    let mut yard = Yard::opens().await;
    let draft = QueueDraft {
        check: TaskCheck::Own("grep -q total result.txt".to_owned()),
        ..yard.draft("one wanders")
    };
    let id = yard.adds(draft).await;
    yard.is_in(id, QueueStep::Working).await;
    let stopped = yard.is_stopped_by_the_person(id).await;
    let agent = yard.agent_of(stopped.session_id.unwrap()).await;
    yard.is_told_by_the_person(agent, "write the total").await;
    yard.is_in(id, QueueStep::Done).await;
    assert!(yard.steps_of(id).contains(&QueueStep::Checking));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_variant_stopped_in_its_chat_is_over_and_can_be_compared_and_taken() {
    let mut yard = Yard::opens().await;
    let draft = ways(&yard, "Fix the total", &["wanders", "two"]);
    let group = yard.tries(draft).await;
    let step = |group: &VariantGroup| group.variant(1).unwrap().course.step;
    let works = |group: &VariantGroup| step(group) == QueueStep::Working;
    yard.until_ways("the first to work", works).await;
    fs::write(yard.at("stop"), "").unwrap();
    let is_over = |group: &VariantGroup| step(group).is_over();
    let over = yard.until_ways("the first to be over", is_over).await;
    let first = over.variant(1).unwrap().clone();
    assert_eq!(first.course.step, QueueStep::Stopped);
    assert_eq!(first.proof.reason, Some(QueueReason::Person));
    tokio::time::sleep(A_FEW_ROUNDS).await;
    let agent = yard.terminal_of(first.session).await;
    let agent = agent.expect("the person may still write to it");
    yard.is_told_by_the_person(agent, "it broods").await;
    comes("the agent to hear it", || {
        yard.read("heard").contains("it broods")
    })
    .await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    let now = yard.terminal_of(first.session).await;
    assert_eq!(now, Some(agent), "it is at the answer");
    fs::write(yard.at("let-go"), "").unwrap();
    let result = folder_of(&yard, first.session).join("result.txt");
    let is_there = || fs::read_to_string(&result).is_ok_and(|text| text == "it broods\n");
    comes("the answer", is_there).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    let now = yard.terminal_of(first.session).await;
    assert_eq!(now, Some(agent), "there is time to write once more");

    let ready = yard.until_ways("the judgement", is_judged).await;
    assert_eq!(steps(&ready), [QueueStep::Stopped, QueueStep::Done]);
    let take = VariantsDo::Take {
        group: group.id,
        no: 1,
    };
    yard.asks(QueueDo::Variants(take)).await;
    let is_taken = |group: &VariantGroup| group.chosen == Some(1);
    yard.until_ways("the first to be taken", is_taken).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn after_a_restart_who_was_stopped_comes_back_and_is_told_nothing() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one wanders")).await;
    yard.is_in(id, QueueStep::Working).await;
    let stopped = yard.is_stopped_by_the_person(id).await;
    let session = stopped.session_id.unwrap();
    let mut yard = yard.begins_anew().await;
    let agent = yard.agent_of(session).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    assert_eq!(yard.read("heard"), "one wanders\n", "nobody asked");
    let started = yard.read("started");
    let conversation = format!("--resume c0de-{session}");
    let last = started.lines().last().unwrap();
    assert!(last.contains(&conversation), "{started}");
    yard.is_told_by_the_person(agent, "go on with the total")
        .await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert!(!done.mended, "it did not fall");
    assert_eq!(yard.read("heard"), "one wanders\ngo on with the total\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn who_was_answered_while_the_queue_stood_still_is_not_started_twice() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one wanders")).await;
    yard.is_in(id, QueueStep::Working).await;
    let stopped = yard.is_stopped_by_the_person(id).await;
    yard.asks(QueueDo::WaitForThePerson).await;
    let mut yard = yard.begins_anew().await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    assert!(store.queue_rules().unwrap().paused);
    assert_eq!(store.queue().unwrap()[0].step, QueueStep::Asked);

    let session = store.session(stopped.session_id.unwrap()).unwrap().unwrap();
    let comes_back = SessionChange::Settled {
        status: AgentStatus::Idle,
        note: Told::Resuming.into(),
        trouble: None,
    };
    let told = BusEvent::Change(session.id, Arc::new(comes_back));
    let told = Letters::default().writes(&told).unwrap();
    yard.window.says(told).await;
    let agent = yard.opens_the_chat_of(&session).await;
    yard.is_told_by_the_person(agent, "go on with the total")
        .await;
    let result = session.project_root.join("result.txt");
    comes("the answer of the agent", || result.exists()).await;
    yard.asks(QueueDo::Resume).await;
    yard.is_in(id, QueueStep::Done).await;
    assert_eq!(
        yard.read("started").lines().count(),
        2,
        "one agent, not two"
    );
    assert_eq!(yard.read("heard"), "one wanders\ngo on with the total\n");
}
