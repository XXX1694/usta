use ade_core::forge::{Author, IssueId, IssueLink, Repo, Standing};
use ade_core::ids::{QueueTaskId, RoutineId};
use ade_core::queue::{
    AfterRule, PlanSeen, PlanWindow, QueueNews, QueueRun, RunWhy, SendState, SendWhy, TaskAfter,
    TaskCheck, TaskIssue, TaskPlace, one_below_another,
};
use ade_core::{
    Cause, Effort, Facts, Limit, ModelChoice, Morning, PermissionMode, Project, ProjectId,
    QueueDraft, QueueReason, QueueRules, QueueStep, QueuedTask, Routine, RoutineDays, RoutineDraft,
    SessionId, Store, TaskSession, time,
};
use chrono::NaiveTime;
use uuid::Uuid;

fn put(store: &Store, draft: QueueDraft) -> QueuedTask {
    let task = QueuedTask::new(draft, store.next_in_the_queue().unwrap(), time::now());
    store.put_in_the_queue(&task, Uuid::now_v7()).unwrap()
}

fn names(store: &Store) -> Vec<String> {
    let queue = store.queue().unwrap().into_iter();
    queue.map(|task| task.text).collect()
}

#[test]
fn a_task_comes_back_whole_in_every_shape() {
    let store = Store::open_in_memory().unwrap();
    let project = ProjectId::new();
    let first = put(&store, QueueDraft::new(project, "First 🦀\nand more"));
    let at = time::now();
    let shapes = [
        (
            TaskPlace::SameCopy(first.id),
            TaskCheck::Own("make test".to_owned()),
            TaskAfter::Task(first.id, AfterRule::Any),
        ),
        (TaskPlace::Main, TaskCheck::Project, TaskAfter::Time(at)),
        (TaskPlace::NewCopy, TaskCheck::None, TaskAfter::Now),
    ];
    let mut expected = vec![first];
    for (place, check, after) in shapes {
        let draft = QueueDraft {
            place,
            check,
            after,
            model: ModelChoice::Haiku,
            effort: Effort::Xhigh,
            mode: PermissionMode::AcceptEdits,
            phone: Some(true),
            ..QueueDraft::new(project, "Next")
        };
        expected.push(put(&store, draft));
    }
    assert_eq!(store.queue().unwrap(), expected);

    let limit = QueueNews::LimitReached {
        limit: Limit::Model("opus".to_owned()),
        continue_at: at,
    };
    let mut task = expected[0].clone();
    for news in [
        QueueNews::Begins(SessionId::new()),
        QueueNews::IsReady,
        QueueNews::Heard,
        limit,
    ] {
        task = task.meets(news, at).unwrap().task;
    }
    task.seen_at = Some(at);
    store
        .keep_queued(std::slice::from_ref(&task), None, None)
        .unwrap();
    assert_eq!(store.queued(task.id).unwrap(), Some(task.clone()));
    assert_eq!(task.reason, Some(QueueReason::Model("opus".to_owned())));
}

#[test]
fn a_task_of_an_issue_keeps_the_issue() {
    let store = Store::open_in_memory().unwrap();
    let repo = Repo::at("https://gitlab.com/harbor/app").unwrap();
    let issue = TaskIssue {
        link: IssueLink {
            id: IssueId { repo, number: 12 },
            title: "Percent field accepts 120".to_owned(),
            closed_at: None,
            told_at: None,
        },
        author: Author {
            login: "devon".to_owned(),
            standing: Standing::Outsider,
        },
        text: "Type 120.".to_owned(),
        branch: "issue-12-percent-field-accepts".to_owned(),
    };
    let draft = QueueDraft {
        issue: Some(Box::new(issue)),
        ..QueueDraft::new(ProjectId::new(), "Work on issue 12")
    };
    let task = put(&store, draft.clone());
    let kept = store.queued(task.id).unwrap().unwrap();
    assert_eq!(kept.draft(), draft);
    let again = kept.clone().changed(kept.draft(), time::now());
    assert_eq!(again.issue, draft.issue, "a change leaves it where it is");
    let mut plain = again;
    plain.issue = None;
    let plain = std::slice::from_ref(&plain);
    store.keep_queued(plain, None, None).unwrap();
    assert_eq!(store.queue().unwrap(), plain, "taken away for good");
    assert!(store.take_out_of_the_queue(task.id).unwrap());
    assert_eq!(store.schema_version().unwrap(), 22, "no step was added");
}

#[test]
fn a_request_told_twice_puts_one_task() {
    let store = Store::open_in_memory().unwrap();
    let draft = QueueDraft::new(ProjectId::new(), "Once");
    let request = Uuid::now_v7();
    let task = QueuedTask::new(draft.clone(), 0, time::now());
    let put = store.put_in_the_queue(&task, request).unwrap();
    let again = QueuedTask::new(draft, 1, time::now());
    assert_eq!(store.put_in_the_queue(&again, request).unwrap(), put);
    assert_eq!(store.queue().unwrap(), [task]);
}

#[test]
fn tasks_put_together_are_all_there_once() {
    let store = Store::open_in_memory().unwrap();
    let project = ProjectId::new();
    let drafts = ["One", "Two", "Three"].map(|text| QueueDraft::new(project, text));
    let tasks = one_below_another(drafts.into(), 0, time::now());
    let request = Uuid::now_v7();
    assert!(store.put_together_in_the_queue(&tasks, request).unwrap());
    assert!(!store.put_together_in_the_queue(&tasks, request).unwrap());
    assert_eq!(store.queue().unwrap(), tasks);
}

#[test]
fn a_step_is_kept_with_its_run_and_its_send_or_not_at_all() {
    let store = Store::open_in_memory().unwrap();
    let task = put(&store, QueueDraft::new(ProjectId::new(), "One"));
    let (session, at) = (SessionId::new(), time::now());
    let begun = task.meets(QueueNews::Begins(session), at).unwrap().task;
    let ready = begun.meets(QueueNews::IsReady, at).unwrap();
    let run = QueueRun::begins(task.id, 1, session, RunWhy::First, at);
    let send = ready.task.send(ready.sends.unwrap(), 1, at).unwrap();
    store
        .keep_queued(std::slice::from_ref(&ready.task), Some(&run), Some(&send))
        .unwrap();
    let kept = store.runs_of(task.id).unwrap();
    assert_eq!(kept, std::slice::from_ref(&run));
    assert_eq!(store.send(&send.key).unwrap(), Some(send.clone()));

    let heard = ready.task.meets(QueueNews::Heard, at).unwrap().task;
    let nobodys = QueueRun::begins(QueueTaskId::new(), 1, session, RunWhy::First, at);
    let refused = store.keep_queued(std::slice::from_ref(&heard), Some(&nobodys), None);
    assert!(refused.is_err());
    let kept = store.queued(task.id).unwrap().unwrap();
    assert_eq!(kept.step, QueueStep::Starting, "nothing of it was written");

    let ended = QueueRun {
        ended_at: Some(at),
        exit: Some(Cause::Killed { signal: Some(9) }),
        dollars: Some(0.42),
        ..run
    };
    store.keep_queued(&[heard], Some(&ended), None).unwrap();
    assert_eq!(store.runs_of(task.id).unwrap(), [ended]);
}

#[test]
fn what_was_heard_is_never_planned_again() {
    let store = Store::open_in_memory().unwrap();
    let task = put(&store, QueueDraft::new(ProjectId::new(), "One"));
    let planned = task.send(SendWhy::Task, 1, time::now()).unwrap();
    let mut heard = planned.clone();
    heard.state = SendState::Heard;
    heard.prompt_id = Some("prompt-1".to_owned());
    for send in [&planned, &heard, &planned] {
        store.keep_send(send).unwrap();
    }
    assert_eq!(store.sends().unwrap(), [heard]);
}

#[test]
fn the_order_is_the_persons_and_a_task_leaves_with_all_that_is_its() {
    let store = Store::open_in_memory().unwrap();
    let project = ProjectId::new();
    let [one, two, three] =
        ["one", "two", "three"].map(|text| put(&store, QueueDraft::new(project, text)));
    store.put_in_order(&[three.id, one.id]).unwrap();
    assert_eq!(names(&store), ["three", "one", "two"]);
    assert_eq!(store.next_in_the_queue().unwrap(), 3);
    let send = one.send(SendWhy::Task, 1, time::now()).unwrap();
    store.keep_send(&send).unwrap();
    assert!(store.take_out_of_the_queue(one.id).unwrap());
    assert!(!store.take_out_of_the_queue(one.id).unwrap());
    assert_eq!(names(&store), ["three", "two"]);
    assert_eq!(store.sends().unwrap(), []);
    drop(two);
}

#[test]
fn a_deleted_session_takes_its_finished_task_and_a_project_all_of_them() {
    let store = Store::open_in_memory().unwrap();
    let project = Project::new("harbor", "/work/harbor");
    store.upsert_project(&project).unwrap();
    let mut session = TaskSession::new("Checkout", "Fix it", "/work/harbor");
    session.project_id = Some(project.id);
    store.upsert_session(&session).unwrap();
    let [mut over, mut working, waiting] =
        ["over", "working", "waiting"].map(|text| put(&store, QueueDraft::new(project.id, text)));
    (over.step, over.session_id) = (QueueStep::Done, Some(session.id));
    (working.step, working.session_id) = (QueueStep::Working, Some(session.id));
    store.keep_queued(&[over, working], None, None).unwrap();
    store.delete_session(session.id).unwrap();
    assert_eq!(names(&store), ["working", "waiting"]);
    store.remove_project(project.id).unwrap();
    assert_eq!(names(&store), [""; 0]);
    assert_eq!(store.queued(waiting.id).unwrap(), None);
}

#[test]
fn a_schedule_is_kept_with_what_it_called_and_goes_with_its_project() {
    let store = Store::open_in_memory().unwrap();
    let project = Project::new("harbor", "/work/harbor");
    store.upsert_project(&project).unwrap();
    let draft = RoutineDraft {
        task: QueueDraft::new(project.id, "Check the dependencies"),
        days: RoutineDays::On(chrono::Weekday::Fri),
        clock: NaiveTime::from_hms_opt(9, 30, 0).unwrap(),
    };
    let now = time::now();
    let routine = Routine::new(RoutineId::new(), draft, now);
    let run = routine.puts(routine.draft.task.clone(), now, 0, now);
    let skipped = routine.skips(QueueReason::Missed(3), now, 1, now);
    let called = [run, skipped];
    store.keep_routine(&routine, &called).unwrap();
    assert_eq!(store.routines().unwrap(), std::slice::from_ref(&routine));
    assert_eq!(store.queue().unwrap(), called);
    let off = routine.turned(false, time::now());
    store.keep_routine(&off, &[]).unwrap();
    assert_eq!(store.routines().unwrap(), [off]);
    store.remove_project(project.id).unwrap();
    assert_eq!(store.routines().unwrap(), []);
    assert_eq!(names(&store), [""; 0]);
}

#[test]
fn the_rules_and_the_plan_outlive_the_host() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let now = time::now();
    let rules = QueueRules {
        paused: true,
        why: Some(Cause::SignInExpired),
        spends_until: Some(now),
        ..QueueRules::default().set(Some(9), Some(15))
    };
    assert_eq!(
        (rules.at_once, rules.reserve),
        (4, 20),
        "held to what may be"
    );
    let seen =
        [PlanWindow::FiveHour, PlanWindow::Model("opus".to_owned())].map(|window| PlanSeen {
            window,
            used: 81,
            resets_at: Some(now),
            seen_at: now,
        });
    {
        let store = Store::open(&file).unwrap();
        assert_eq!(store.queue_rules().unwrap(), QueueRules::default());
        store.keep_queue_rules(&rules).unwrap();
        for seen in &seen {
            store.keep_plan_seen(seen).unwrap();
            store.keep_plan_seen(seen).unwrap();
        }
    }
    let store = Store::open(&file).unwrap();
    assert_eq!(store.queue_rules().unwrap(), rules);
    assert_eq!(store.plan_seen().unwrap(), seen);
}

#[test]
fn a_morning_is_kept_with_its_task_and_the_last_one_counts() {
    let store = Store::open_in_memory().unwrap();
    let mut task = put(&store, QueueDraft::new(ProjectId::new(), "Fix it"));
    assert_eq!(store.mornings().unwrap(), []);
    task.step = QueueStep::Done;
    let run = QueueRun::begins(task.id, 1, SessionId::new(), RunWhy::First, time::now());
    store
        .keep_queued(std::slice::from_ref(&task), Some(&run), None)
        .unwrap();
    let ended = QueueRun {
        ended_at: Some(time::now()),
        dollars: Some(0.5),
        ..run
    };
    store.keep_run(&ended).unwrap();
    let runs = store.runs_of(task.id).unwrap();
    assert_eq!(runs, [ended]);
    for was_alone in [false, true] {
        let facts = Facts {
            runs: &runs,
            proofs: Vec::new(),
            private_files: Vec::new(),
            was_alone,
            without_a_phone: None,
            left_a_command: was_alone,
            without_a_base: false,
            changed_nothing: was_alone,
            said: None,
        };
        let morning = Morning::of(&task, facts, time::now());
        store.keep_morning(&morning).unwrap();
        assert_eq!(store.mornings().unwrap(), [morning]);
    }
    assert_eq!(store.queue().unwrap(), [task], "the task itself stays");
}
