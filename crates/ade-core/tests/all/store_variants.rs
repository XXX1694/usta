use std::collections::HashMap;

use ade_core::queue::{PlanSpent, PlanWindow, QueueNews, QueueRun, RunWhy};
use ade_core::{
    Folder, GroupHeld, GroupState, Kept, ModelChoice, NoPicture, PlanStep, Project, ProjectId,
    QueueDraft, QueueReason, QueueStep, QueuedTask, SessionId, Size, Store, TaskCheck, Touched,
    VariantCheck, VariantChecks, VariantDraft, VariantGroup, VariantGroupId, VariantPicture,
    VariantsDraft, WhyStays, time,
};
use chrono::TimeDelta;

fn group_in(project: ProjectId) -> (VariantGroup, Vec<QueuedTask>) {
    let each = [
        VariantDraft::default(),
        VariantDraft {
            model: ModelChoice::Fable,
            hint: "Без новых зависимостей".to_owned(),
            ..VariantDraft::default()
        },
    ];
    let mut draft = VariantsDraft::new(project, "Fix the rounding", each);
    draft.check = TaskCheck::Own("make test".to_owned());
    let base = ("7c2e91a0".to_owned(), None);
    VariantGroup::of(VariantGroupId::new(), &draft, base, 0, time::now())
}

#[test]
fn a_group_comes_back_whole_with_everything_it_knows() {
    let store = Store::open_in_memory().unwrap();
    let (mut group, tasks) = group_in(ProjectId::new());
    assert!(store.begin_variants(&group, &tasks).unwrap());
    assert_eq!(store.variant_groups().unwrap(), [group.clone()]);
    assert_eq!(store.queue().unwrap(), tasks);

    let at = time::now();
    group.held = Some(GroupHeld::NoCopies { needed: 2, free: 1 });
    store.keep_variants(&group).unwrap();
    assert_eq!(store.variant_groups().unwrap(), [group.clone()]);
    (group.held, group.has_copies, group.is_judged) = (None, true, true);
    (group.state, group.chosen, group.chosen_at) = (GroupState::Chosen, Some(1), Some(at));
    (group.keep_until, group.came_to) = (Some(at + TimeDelta::days(7)), Some(6));
    let second = group.variant_mut(2).unwrap();
    second.course = second.course.clone().goes(QueueStep::Failed, at);
    second.proof.ended = Some(QueueStep::Failed);
    second.proof.reason = Some(QueueReason::Silent);
    second.proof.said = Some("Готово".to_owned());
    second.proof.checks = VariantChecks::Ran(vec![VariantCheck {
        name: "tests".to_owned(),
        passed: false,
        how: "exit code 1".to_owned(),
    }]);
    second.proof.size = Some(Size {
        files: 8,
        added: 99,
        removed: 10,
    });
    second.proof.touched = Touched::by(["tests/total.rs"]);
    second.proof.picture = VariantPicture::Missing(NoPicture::NoDevCommand);
    second.proof.dollars = Some(2.1);
    second.kept = Some(Kept {
        point: "1".to_owned(),
        print: "tree".to_owned(),
        left_out: vec!["notes.mov".to_owned()],
        branch: Some("task/one".to_owned()),
        made_its_branch: true,
        head: Some("7c2e91a0".to_owned()),
        leaves_at: at + TimeDelta::days(7),
    });
    second.folder = Folder::Stays(WhyStays::NotSaved("notes.mov".to_owned()));
    store.keep_variants(&group).unwrap();
    assert_eq!(store.variant_groups().unwrap(), [group.clone()]);
    store.forget_variants(group.id).unwrap();
    assert!(store.variant_groups().unwrap().is_empty());
}

#[test]
fn an_order_that_comes_twice_makes_one_group() {
    let store = Store::open_in_memory().unwrap();
    let project = ProjectId::new();
    let (group, tasks) = group_in(project);
    assert!(store.begin_variants(&group, &tasks).unwrap());
    let (mut again, others) = group_in(project);
    again.id = group.id;
    assert!(!store.begin_variants(&again, &others).unwrap());
    assert_eq!(store.queue().unwrap(), tasks);
}

#[test]
fn a_project_that_is_removed_takes_its_groups_along() {
    let store = Store::open_in_memory().unwrap();
    let project = Project::new("harbor", "/work/harbor");
    store.upsert_project(&project).unwrap();
    let (group, tasks) = group_in(project.id);
    store.begin_variants(&group, &tasks).unwrap();
    let removed = ade_core::BusEvent::ProjectRemoved(project.id);
    store.record(&[removed]).unwrap();
    assert!(store.variant_groups().unwrap().is_empty());
    assert!(store.queue().unwrap().is_empty());
}

fn finished(store: &Store, project: ProjectId, model: ModelChoice, dollars: &[f64]) {
    let at = time::now();
    let draft = QueueDraft {
        model,
        ..QueueDraft::new(project, "Fix")
    };
    let mut task = QueuedTask::new(draft, 0, at);
    let session = SessionId::new();
    (task.step, task.ended_at) = (QueueStep::Done, Some(at));
    store.keep_queued(&[task.clone()], None, None).unwrap();
    for (number, dollars) in (1..).zip(dollars) {
        let mut run = QueueRun::begins(task.id, number, session, RunWhy::First, at);
        run.dollars = Some(*dollars);
        run.five_hour = PlanSpent::default();
        store.keep_run(&run).unwrap();
    }
}

#[test]
fn the_price_of_a_task_is_the_sum_of_its_runs_and_only_of_what_was_finished() {
    let store = Store::open_in_memory().unwrap();
    let (here, there) = (ProjectId::new(), ProjectId::new());
    finished(&store, here, ModelChoice::Opus, &[0.5, 0.6]);
    finished(&store, there, ModelChoice::Opus, &[2.0]);
    finished(&store, here, ModelChoice::Haiku, &[0.0]);
    let mut stopped = QueuedTask::new(QueueDraft::new(here, "Stop"), 0, time::now());
    stopped = stopped
        .meets(QueueNews::StoppedBy(QueueReason::Person), time::now())
        .unwrap()
        .task;
    store.keep_queued(&[stopped], None, None).unwrap();
    let prices = store.prices(here, time::now()).unwrap();
    let of_opus = &prices[&ModelChoice::Opus];
    assert_eq!(of_opus.here, [1.1]);
    assert_eq!(of_opus.everywhere.len(), 2);
    assert_eq!(prices.len(), 1);
    let later = time::now() + TimeDelta::days(31);
    assert_eq!(store.prices(here, later).unwrap(), HashMap::new());
}

#[test]
fn steps_of_the_plan_are_kept_for_thirty_days() {
    let store = Store::open_in_memory().unwrap();
    let now = time::now();
    let step = |days: i64| PlanStep {
        window: PlanWindow::FiveHour,
        resets_at: None,
        from_at: now - TimeDelta::days(days) - TimeDelta::hours(1),
        to_at: now - TimeDelta::days(days),
        rise: 4,
        dollars: 3.0,
    };
    for days in [31, 20, 0] {
        store.keep_plan_step(&step(days)).unwrap();
    }
    assert_eq!(store.plan_steps().unwrap(), [step(20), step(0)]);
}
