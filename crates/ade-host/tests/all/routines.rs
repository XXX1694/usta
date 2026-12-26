use std::fs;
use std::time::{Duration, Instant};

use ade_core::{
    DraftRefused, Notice, Outcome, QueueAsk, QueueDo, QueueReason, QueueStep, QueuedTask,
    RoutineDays, RoutineDo, RoutineDraft, RoutineId, SessionId, Store, time,
};
use ade_host::wire::{ToHost, ToWindow};
use chrono::{Local, NaiveTime, TimeDelta, Timelike};

use crate::own_process::ran_in_its_own_process;
use crate::window::PATIENCE;
use crate::yard::Yard;

const A_FEW_ROUNDS: Duration = Duration::from_secs(5);
const PAST_ITS_TIME: TimeDelta = TimeDelta::minutes(12);
const A_DAY: TimeDelta = TimeDelta::days(1);

fn in_ten_minutes() -> NaiveTime {
    let at = (time::now() + TimeDelta::minutes(10)).with_timezone(&Local);
    NaiveTime::from_hms_opt(at.hour(), at.minute(), 0).unwrap()
}

fn draft(yard: &Yard, text: &str) -> RoutineDraft {
    RoutineDraft {
        task: yard.draft(text),
        days: RoutineDays::Every,
        clock: in_ten_minutes(),
    }
}

impl Yard {
    pub async fn schedules(&mut self, text: &str) -> RoutineId {
        let ask = QueueAsk::new(QueueDo::Routine(RoutineDo::Add(draft(self, text))));
        let id = RoutineId::from_uuid(ask.request);
        for _ in 0..2 {
            self.window.says(ToHost::Queue(ask.clone())).await;
        }
        let begun = Instant::now();
        let store = Store::open(&self.at("usta.db")).unwrap();
        while !store.routines().unwrap().iter().any(|it| it.id == id) {
            assert!(begun.elapsed() < PATIENCE, "the schedule is not kept");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(store.routines().unwrap().len(), 1, "told twice, kept once");
        id
    }

    pub async fn run_of(
        &mut self,
        id: RoutineId,
        step: QueueStep,
        not: &[&QueuedTask],
    ) -> QueuedTask {
        let known: Vec<_> = not.iter().map(|task| task.id).collect();
        let is_it = |task: &QueuedTask| {
            task.is_called_by(id) && task.step == step && !known.contains(&task.id)
        };
        self.until(&format!("a run to be in {step:?}"), is_it).await
    }

    async fn folder_of(&self, task: &QueuedTask) -> std::path::PathBuf {
        let store = Store::open(&self.at("usta.db")).unwrap();
        let session: SessionId = task.session_id.unwrap();
        let begun = Instant::now();
        loop {
            if let Some(known) = store.session(session).unwrap() {
                return known.project_root;
            }
            assert!(begun.elapsed() < PATIENCE, "its session is not written");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_schedule_puts_its_task_in_the_queue_every_time_in_a_new_worktree() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.schedules("check the dependencies").await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    assert_eq!(yard.read("started"), "", "it is not its time");
    time::goes_ahead_for_all(PAST_ITS_TIME);
    let first = yard.run_of(id, QueueStep::Done, &[]).await;
    let first_folder = yard.folder_of(&first).await;
    time::goes_ahead_for_all(A_DAY);
    let second = yard.run_of(id, QueueStep::Done, &[&first]).await;
    assert_ne!(yard.folder_of(&second).await, first_folder);
    assert!(!yard.shop.root.join("result.txt").exists());
    let text = "check the dependencies\n";
    assert_eq!(yard.read("heard"), text.repeat(2));
    let due = |task: &QueuedTask| task.call.unwrap().due;
    assert_eq!(due(&second) - due(&first), A_DAY);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_due_while_nobody_was_there_is_told_once_and_not_caught_up_with() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.schedules("check the dependencies").await;
    let shop = yard.shop.clone();
    drop(yard.window);
    let folder = yard.house.stops().await;
    time::goes_ahead_for_all(TimeDelta::days(3) + TimeDelta::hours(2));
    let mut yard = Yard::over(folder, shop).await;
    let missed = yard.run_of(id, QueueStep::Skipped, &[]).await;
    assert_eq!(missed.reason, Some(QueueReason::Missed(4)));
    tokio::time::sleep(A_FEW_ROUNDS).await;
    assert_eq!(yard.read("started"), "", "nothing is caught up with");
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let mornings = store.mornings().unwrap();
    let told: Vec<_> = mornings.iter().map(|it| (it.task, it.outcome)).collect();
    assert_eq!(told, [(missed.id, Outcome::Skipped)]);
    time::goes_ahead_for_all(A_DAY - TimeDelta::hours(1) - TimeDelta::minutes(40));
    let run = yard.run_of(id, QueueStep::Done, &[]).await;
    let is_past = |task: &QueuedTask| task.id == missed.id && task.seen_at.is_some();
    yard.until("the missed one to be a thing of the past", is_past)
        .await;
    assert_eq!(yard.read("heard").lines().count(), 1);
    assert!(store.queued(run.id).unwrap().unwrap().seen_at.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_does_not_begin_while_the_one_before_it_goes() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.schedules("one asks").await;
    time::goes_ahead_for_all(PAST_ITS_TIME);
    let first = yard.run_of(id, QueueStep::Asked, &[]).await;
    for times in [1, 2] {
        time::goes_ahead_for_all(A_DAY);
        let is_told = |task: &QueuedTask| {
            let why = Some(QueueReason::StillGoes(times));
            task.is_called_by(id) && task.id != first.id && task.reason == why
        };
        let skipped = yard.until("it to be told", is_told).await;
        assert_eq!(skipped.step, QueueStep::Skipped);
    }
    let run_now = QueueAsk::new(QueueDo::Routine(RoutineDo::RunNow(id)));
    let request = run_now.request;
    yard.window.says(ToHost::Queue(run_now)).await;
    let refused = Some(DraftRefused::StillGoes);
    while yard.window.hears().await != ToWindow::Queued(request, refused) {}
    assert_eq!(yard.read("started").lines().count(), 1);
    let store = Store::open(&yard.at("usta.db")).unwrap();
    assert_eq!(store.queue().unwrap().len(), 2, "one line for both");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_keeps_to_the_reserve_of_the_plan() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.schedules("check the dependencies").await;
    let uses = yard.adds(yard.draft("this uses the plan")).await;
    yard.is_in(uses, QueueStep::Limited).await;
    time::goes_ahead_for_all(PAST_ITS_TIME);
    let waits =
        |task: &QueuedTask| task.is_called_by(id) && task.reason == Some(QueueReason::Reserve);
    yard.until("the run to wait for the plan", waits).await;
    assert_eq!(yard.read("started").lines().count(), 1);
    yard.asks(QueueDo::SpendReserve).await;
    yard.run_of(id, QueueStep::Done, &[]).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_newer_finding_takes_the_place_of_the_older_one_when_nothing_was_changed() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.schedules("only looks around").await;
    time::goes_ahead_for_all(PAST_ITS_TIME);
    let first = yard.run_of(id, QueueStep::Done, &[]).await;
    time::goes_ahead_for_all(A_DAY);
    let second = yard.run_of(id, QueueStep::Done, &[&first]).await;
    let is_past = |task: &QueuedTask| task.id == first.id && task.seen_at.is_some();
    yard.until("the older finding to go", is_past).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    assert!(store.queued(second.id).unwrap().unwrap().seen_at.is_none());
    let said = Notice::ChangedNothing(Some("Two packages are old. The rest is fresh.".to_owned()));
    let mornings = store.mornings().unwrap();
    let own = mornings.iter().find(|morning| morning.task == second.id);
    assert!(own.unwrap().notices.contains(&said), "{own:#?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_schedule_that_was_turned_off_takes_back_what_waits_and_calls_nobody() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    yard.asks(QueueDo::Pause).await;
    let id = yard.schedules("check the dependencies").await;
    time::goes_ahead_for_all(PAST_ITS_TIME);
    yard.run_of(id, QueueStep::Waiting, &[]).await;
    yard.asks(QueueDo::Routine(RoutineDo::Turn(id, false)))
        .await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let begun = Instant::now();
    while !store.queue().unwrap().is_empty() {
        assert!(begun.elapsed() < PATIENCE, "its run still waits");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    yard.asks(QueueDo::Resume).await;
    time::goes_ahead_for_all(A_DAY);
    tokio::time::sleep(A_FEW_ROUNDS).await;
    assert_eq!(yard.read("started"), "");
    assert!(store.queue().unwrap().is_empty());
}

fn the_disk(yard: &Yard, is_full: bool) {
    let store = rusqlite::Connection::open(yard.at("usta.db")).unwrap();
    store.busy_timeout(PATIENCE).unwrap();
    for table in ["queue_routines", "queue_tasks"] {
        for act in ["INSERT", "UPDATE", "DELETE"] {
            let name = format!("full_{table}_{act}");
            let turns = match is_full {
                true => format!(
                    "CREATE TRIGGER {name} BEFORE {act} ON {table} \
                     BEGIN SELECT RAISE(ABORT, 'database or disk is full'); END"
                ),
                false => format!("DROP TRIGGER {name}"),
            };
            store.execute_batch(&turns).unwrap();
        }
    }
}

async fn answered(yard: &mut Yard, wants: QueueDo) -> Option<DraftRefused> {
    let ask = QueueAsk::new(wants);
    let request = ask.request;
    yard.window.says(ToHost::Queue(ask)).await;
    loop {
        if let ToWindow::Queued(known, refused) = yard.window.hears().await
            && known == request
        {
            return refused;
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_not_written_down_is_not_said_to_be_done() {
    let mut yard = Yard::opens().await;
    yard.asks(QueueDo::Pause).await;
    let id = yard.schedules("one looks").await;
    let task = yard.adds(yard.draft("one")).await;
    let another = RoutineDo::Add(draft(&yard, "one more"));
    let another_task = yard.draft("one more");
    let asks = [
        QueueDo::Routine(another),
        QueueDo::Routine(RoutineDo::Edit(id, draft(&yard, "other words"))),
        QueueDo::Routine(RoutineDo::Turn(id, false)),
        QueueDo::Routine(RoutineDo::RunNow(id)),
        QueueDo::Routine(RoutineDo::Remove(id)),
        QueueDo::Add(another_task.clone()),
        QueueDo::Edit(task, another_task),
        QueueDo::Remove(task),
    ];
    the_disk(&yard, true);
    for wants in asks.clone() {
        let told = format!("{wants:?}");
        let refused = answered(&mut yard, wants).await;
        assert_eq!(refused, Some(DraftRefused::NotKept), "{told}");
    }
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let [routine] = &store.routines().unwrap()[..] else {
        panic!("one schedule");
    };
    assert_eq!((routine.id, routine.is_on), (id, true));
    assert_eq!(routine.draft.task.text, "one looks");
    assert_eq!(store.queue().unwrap().len(), 1);
    the_disk(&yard, false);
    let removes = QueueDo::Routine(RoutineDo::Remove(id));
    assert_eq!(answered(&mut yard, removes).await, None, "it still knew it");
    assert_eq!(store.routines().unwrap(), []);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_schedule_is_kept_for_long_and_holds_no_key() {
    let mut yard = Yard::opens().await;
    fs::write(yard.shop.root.join(".env"), "PASSWORD=quiet-harbour-7341\n").unwrap();
    let key = format!("ghp_{}", "a1B2".repeat(9));
    for text in [
        format!("sign in with {key}"),
        "sign in with quiet-harbour-7341".to_owned(),
    ] {
        let wants = RoutineDo::Add(draft(&yard, &text));
        let ask = QueueAsk::new(QueueDo::Routine(wants));
        let request = ask.request;
        yard.window.says(ToHost::Queue(ask)).await;
        let refused = Some(DraftRefused::HoldsAKey);
        while yard.window.hears().await != ToWindow::Queued(request, refused) {}
    }
    let store = Store::open(&yard.at("usta.db")).unwrap();
    assert_eq!(store.routines().unwrap(), []);
}
