use ade_core::{AfterRule, ModelChoice, QueueDraft, QueueTaskId, time};

use super::*;

const SHOP: &str = "/work/shop";

struct Yard {
    shop: ProjectId,
    tasks: Vec<QueuedTask>,
    rules: QueueRules,
    plan: Vec<PlanSeen>,
    busy: HashSet<PathBuf>,
    copies: HashMap<ProjectId, usize>,
    sessions: HashMap<SessionId, Arc<TaskSession>>,
    free_space: Option<u64>,
    battery_is_low: bool,
    is_offline: bool,
    plan_is_told: bool,
    now: DateTime<Utc>,
}

fn seen(window: PlanWindow, used: u8, now: DateTime<Utc>) -> PlanSeen {
    PlanSeen {
        window,
        used,
        resets_at: Some(now + TimeDelta::hours(2)),
        seen_at: now,
    }
}

impl Yard {
    fn quiet() -> Self {
        let now = time::now();
        Self {
            shop: ProjectId::new(),
            tasks: Vec::new(),
            rules: QueueRules::default(),
            plan: vec![seen(PlanWindow::FiveHour, 10, now)],
            busy: HashSet::new(),
            copies: HashMap::new(),
            sessions: HashMap::new(),
            free_space: Some(LEAST_SPACE),
            battery_is_low: false,
            is_offline: false,
            plan_is_told: true,
            now,
        }
    }

    fn puts(&mut self, step: QueueStep, change: impl FnOnce(&mut QueuedTask)) -> QueueTaskId {
        let draft = QueueDraft::new(self.shop, "Fix it");
        let mut task = QueuedTask::new(draft, 0, self.now);
        task.step = step;
        change(&mut task);
        let id = task.id;
        self.tasks.push(task);
        id
    }

    fn looks(&self, change: impl FnOnce(&mut QueuedTask)) -> Look {
        let mut task = QueuedTask::new(QueueDraft::new(self.shop, "Next"), 9, self.now);
        change(&mut task);
        let roots = HashMap::from([(self.shop, PathBuf::from(SHOP))]);
        let ground = Ground {
            tasks: &self.tasks,
            rules: &self.rules,
            plan: &self.plan,
            plan_is_told: self.plan_is_told,
            busy: &self.busy,
            roots: &roots,
            copies: &self.copies,
            sessions: &self.sessions,
            free_space: self.free_space,
            battery_is_low: self.battery_is_low,
            is_offline: self.is_offline,
            now: self.now,
        };
        ground.looks_at(&task)
    }
}

fn plain(_: &mut QueuedTask) {}

#[test]
fn two_work_at_once_and_who_asks_gives_its_place_away() {
    let mut yard = Yard::quiet();
    yard.puts(QueueStep::Working, plain);
    assert_eq!(yard.looks(plain), Look::Goes);
    yard.puts(QueueStep::Preparing, plain);
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::Places));
    yard.tasks[0].step = QueueStep::Asked;
    assert_eq!(yard.looks(plain), Look::Goes);
    for _ in 1..MOST_ASKED {
        yard.puts(QueueStep::Asked, plain);
    }
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::AskedMany));
}

#[test]
fn who_waits_for_another_goes_when_that_one_ended_as_it_should() {
    let mut yard = Yard::quiet();
    let before = yard.puts(QueueStep::Asked, plain);
    let after = |rule| move |task: &mut QueuedTask| task.after = TaskAfter::Task(before, rule);
    let waits = Look::Waits(QueueReason::AfterTask(before));
    assert_eq!(yard.looks(after(AfterRule::Good)), waits);
    yard.tasks[0].step = QueueStep::Done;
    assert_eq!(yard.looks(after(AfterRule::Good)), Look::Goes);
    yard.tasks[0].step = QueueStep::Failed;
    assert_eq!(yard.looks(after(AfterRule::Good)), Look::Never);
    assert_eq!(yard.looks(after(AfterRule::Any)), Look::Goes);
    yard.tasks.clear();
    assert_eq!(yard.looks(after(AfterRule::Any)), Look::Never);
}

#[test]
fn a_time_that_passed_long_ago_is_not_caught_up_with() {
    let yard = Yard::quiet();
    let now = yard.now;
    let at = |hours| {
        move |task: &mut QueuedTask| {
            task.after = TaskAfter::Time(now + TimeDelta::hours(hours));
        }
    };
    let later = now + TimeDelta::hours(1);
    assert_eq!(
        yard.looks(at(1)),
        Look::Waits(QueueReason::AfterTime(later))
    );
    assert_eq!(yard.looks(at(-3)), Look::Goes);
    assert_eq!(yard.looks(at(-5)), Look::Waits(QueueReason::Late));
}

#[test]
fn the_main_folder_takes_one_at_a_time_and_not_beside_a_person() {
    let mut yard = Yard::quiet();
    let main = |task: &mut QueuedTask| task.place = TaskPlace::Main;
    assert_eq!(yard.looks(main), Look::Goes);
    yard.busy.insert(PathBuf::from(SHOP));
    assert_eq!(yard.looks(main), Look::Waits(QueueReason::FolderBusy));
    assert_eq!(yard.looks(plain), Look::Goes, "a copy is another folder");
    yard.busy.clear();
    yard.puts(QueueStep::Asked, main);
    assert_eq!(yard.looks(main), Look::Waits(QueueReason::FolderBusy));
}

#[test]
fn a_copy_takes_one_at_a_time_and_not_beside_a_person() {
    let mut yard = Yard::quiet();
    let copy = PathBuf::from("/work/copies/slot-1");
    let session = TaskSession::new("First", "", &copy);
    let owner = yard.puts(QueueStep::Done, |task| task.session_id = Some(session.id));
    yard.sessions.insert(session.id, Arc::new(session));
    let beside = |rule| {
        move |task: &mut QueuedTask| {
            task.place = TaskPlace::SameCopy(owner);
            task.after = TaskAfter::Task(owner, rule);
        }
    };
    let next = beside(AfterRule::Good);
    let waits = Look::Waits(QueueReason::AfterTask(owner));
    assert_eq!(yard.looks(next), Look::Goes);
    yard.busy.insert(copy.clone());
    let beside_a_person = Look::Waits(QueueReason::FolderBusy);
    assert_eq!(yard.looks(next), beside_a_person, "no task is waited for");
    assert_eq!(yard.looks(plain), Look::Goes, "another copy is free");
    yard.busy.clear();
    yard.puts(QueueStep::Asked, next);
    assert_eq!(yard.looks(next), waits, "another one is there already");
    yard.busy.insert(copy);
    assert_eq!(yard.looks(next), waits, "a task is named before a person");
    yard.busy.clear();
    yard.tasks[1].step = QueueStep::Failed;
    assert_eq!(yard.looks(next), Look::Goes);
    yard.tasks[0].step = QueueStep::Asked;
    let at_once = |task: &mut QueuedTask| task.place = TaskPlace::SameCopy(owner);
    assert_eq!(yard.looks(at_once), waits, "it did not end yet");
}

#[test]
fn a_new_copy_needs_room() {
    let mut yard = Yard::quiet();
    yard.free_space = Some(LEAST_SPACE - 1);
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::NoSpace));
    let main = |task: &mut QueuedTask| task.place = TaskPlace::Main;
    assert_eq!(yard.looks(main), Look::Goes);
    yard.free_space = None;
    yard.copies.insert(yard.shop, usize::from(MOST_COPIES));
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::NoSpace));
}

#[test]
fn the_reserve_is_kept_until_the_person_spends_it() {
    let mut yard = Yard::quiet();
    yard.plan = vec![seen(PlanWindow::Weekly, 80, yard.now)];
    let kept = Look::Waits(QueueReason::Reserve);
    assert_eq!(yard.looks(plain), kept);
    yard.rules.spends_until = Some(yard.now + TimeDelta::hours(1));
    assert_eq!(yard.looks(plain), Look::Goes);
    yard.rules.spends_until = Some(yard.now);
    assert_eq!(yard.looks(plain), kept);
    yard.rules.reserve = 0;
    assert_eq!(yard.looks(plain), Look::Goes);
    yard.rules.reserve = 10;
    assert_eq!(yard.looks(plain), Look::Goes, "80 is under 90");
    yard.plan[0].used = 95;
    yard.plan[0].resets_at = Some(yard.now);
    assert_eq!(yard.looks(plain), Look::Goes, "it was reset meanwhile");
}

#[test]
fn the_window_of_a_model_is_about_that_model_only() {
    let mut yard = Yard::quiet();
    let of_opus = PlanWindow::Model("Opus".to_owned());
    yard.plan.push(seen(of_opus, 90, yard.now));
    let with = |model| move |task: &mut QueuedTask| task.model = model;
    assert_eq!(
        yard.looks(with(ModelChoice::Opus)),
        Look::Waits(QueueReason::Reserve)
    );
    assert_eq!(yard.looks(with(ModelChoice::Sonnet)), Look::Goes);
}

#[test]
fn without_a_number_one_goes_ahead_and_the_next_waits_for_it() {
    let mut yard = Yard::quiet();
    yard.plan[0].seen_at = yard.now - TimeDelta::minutes(31);
    assert_eq!(yard.looks(plain), Look::Goes);
    yard.puts(QueueStep::Working, plain);
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::Reserve));
    yard.plan_is_told = false;
    assert_eq!(yard.looks(plain), Look::Goes, "no number will ever come");
}

#[test]
fn a_pause_and_a_host_that_was_down_wait_for_the_person() {
    let mut yard = Yard::quiet();
    let was_down = |task: &mut QueuedTask| task.reason = Some(QueueReason::HostWasDown);
    assert_eq!(yard.looks(was_down), Look::Waits(QueueReason::HostWasDown));
    yard.rules.paused = true;
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::Paused));
}

#[test]
fn a_low_battery_lets_nothing_new_begin_and_leaves_who_works() {
    let mut yard = Yard::quiet();
    yard.puts(QueueStep::Working, plain);
    assert_eq!(yard.looks(plain), Look::Goes);
    yard.battery_is_low = true;
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::Battery));
    yard.rules.paused = true;
    assert_eq!(yard.looks(plain), Look::Waits(QueueReason::Paused));
}

#[test]
fn without_a_network_nothing_new_begins() {
    let mut yard = Yard::quiet();
    assert_eq!(yard.looks(|_| {}), Look::Goes);
    yard.is_offline = true;
    let offline = QueueReason::Fault(Cause::Offline);
    assert_eq!(yard.looks(|_| {}), Look::Waits(offline));
}
