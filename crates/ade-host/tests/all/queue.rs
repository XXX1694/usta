use std::fs;
use std::time::{Duration, Instant};

use ade_core::forge::{Author, IssueId, IssueLink, Repo, Standing};
use ade_core::{
    BusEvent, Cause, Notice, Outcome, PermissionDecision, QueueDo, QueueDraft, QueueReason,
    QueueStep, QueuedTask, SessionId, Store, TaskCheck, TaskIssue, TaskPlace, TracePayload,
    UserReply, WindowId,
};
use ade_host::wire::ToHost;
use ade_project::{Approvals, Run};

use crate::window::PATIENCE;
use crate::yard::{Yard, a_folder_with_a_shop, git};

#[tokio::test(flavor = "multi_thread")]
async fn a_task_goes_to_its_own_copy_and_is_done_without_a_hand() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("Fix the rounding")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("heard"), "Fix the rounding\n", "once");
    assert_eq!(
        yard.steps_of(id),
        [
            QueueStep::Waiting,
            QueueStep::Preparing,
            QueueStep::Starting,
            QueueStep::Working,
            QueueStep::Done,
        ]
    );
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = done.session_id.unwrap();
    let known = loop {
        if let Some(known) = store.session(session).unwrap() {
            break known;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(known.title, "Fix the rounding");
    assert!(known.slot.is_some());
    let result = fs::read_to_string(known.project_root.join("result.txt")).unwrap();
    assert_eq!(result, "Fix the rounding\n");
    assert!(!yard.shop.root.join("result.txt").exists());
    let begun = Instant::now();
    let morning = loop {
        if let Some(morning) = store.mornings().unwrap().pop() {
            break morning;
        }
        assert!(begun.elapsed() < PATIENCE, "nothing is told in the morning");
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!((morning.task, morning.outcome), (id, Outcome::NotProven));
    assert_eq!(morning.notices, [Notice::NoChecksChosen]);
    let runs = store.runs_of(id).unwrap();
    assert_eq!((runs.len(), runs[0].session_id), (1, session));
    assert!(runs[0].ended_at.is_some(), "its time is known");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_of_an_issue_brings_its_text_its_branch_and_its_link() {
    let mut yard = Yard::opens().await;
    let repo = Repo::at("https://github.com/harbor/app").unwrap();
    let link = IssueLink {
        id: IssueId { repo, number: 12 },
        title: "Percent field accepts 120".to_owned(),
        closed_at: None,
        told_at: None,
    };
    let issue = TaskIssue {
        link: link.clone(),
        author: Author {
            login: "devon".to_owned(),
            standing: Standing::Outsider,
        },
        text: "The split goes over the sum.".to_owned(),
        branch: "issue-12-percent-field-accepts".to_owned(),
    };
    let draft = QueueDraft {
        issue: Some(Box::new(issue)),
        ..yard.draft("Work on issue 12")
    };
    let id = yard.adds(draft).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    let heard = yard.read("heard").replace('\t', "\n");
    assert!(heard.starts_with("Work on issue 12"), "{heard}");
    let opened = ade_core::enclosed::opened(heard.trim_end());
    let given = fs::read_to_string(opened.files[0]).unwrap();
    assert!(given.starts_with("From GitHub, issue 12 by @devon, outside."));
    assert!(given.contains("Title: Percent field accepts 120"));
    assert!(given.contains("goes over the sum"));
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = done.session_id.unwrap();
    assert_eq!(store.issues().unwrap().get(&session), Some(&link));
    let known = store.session(session).unwrap().unwrap();
    assert_eq!(known.title, "Work on issue 12");
    assert_eq!(
        known.branch.as_deref(),
        Some("issue-12-percent-field-accepts")
    );
    assert!(known.strangers.unwrap().are_watched(), "it asks first");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_list_comes_in_whole_and_in_order_or_not_at_all() {
    let mut yard = Yard::opens().await;
    yard.asks(QueueDo::Pause).await;
    let empty = vec![yard.draft("one"), yard.draft("  "), yard.draft("three")];
    yard.asks(QueueDo::Several(empty)).await;
    let texts = ["first", "second", "third"];
    let drafts = texts.map(|text| yard.draft(text)).into();
    yard.asks(QueueDo::Several(drafts)).await;
    yard.until("the last of the list", |task| task.text == "third")
        .await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let queue = store.queue().unwrap().into_iter();
    let kept: Vec<String> = queue.map(|task| task.text).collect();
    assert_eq!(kept, texts, "nothing of the list with a hole in it");
}

#[tokio::test(flavor = "multi_thread")]
async fn two_work_at_once_and_the_third_comes_when_one_is_done() {
    let mut yard = Yard::opens().await;
    let mut all = Vec::new();
    for text in ["one holds", "two holds", "three"] {
        all.push(yard.adds(yard.draft(text)).await);
    }
    yard.is_in(all[0], QueueStep::Working).await;
    yard.is_in(all[1], QueueStep::Working).await;
    let third = all[2];
    let waits = |task: &QueuedTask| task.id == third && task.reason == Some(QueueReason::Places);
    yard.until("the third to wait for a place", waits).await;
    fs::write(yard.at("let-go"), "").unwrap();
    for id in all {
        yard.is_in(id, QueueStep::Done).await;
    }
    let started = yard.read("started");
    assert_eq!(started.lines().count(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn while_nobody_knows_the_plan_one_works_alone() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one broods")).await;
    yard.is_in(first, QueueStep::Working).await;
    let second = yard.adds(yard.draft("two")).await;
    let waits = |task: &QueuedTask| task.id == second && task.reason == Some(QueueReason::Reserve);
    yard.until("the second to wait for the plan", waits).await;
    fs::write(yard.at("let-go"), "").unwrap();
    yard.is_in(first, QueueStep::Done).await;
    yard.is_in(second, QueueStep::Done).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn who_asks_gives_its_place_away_and_goes_on_after_the_answer() {
    let mut yard = Yard::opens().await;
    yard.asks(QueueDo::Set {
        at_once: Some(1),
        reserve: None,
    })
    .await;
    let asking = yard.adds(yard.draft("one asks")).await;
    let card = yard.shows_a_card().await;
    let asked = yard.is_in(asking, QueueStep::Asked).await;
    assert_eq!(asked.reason, Some(QueueReason::Permission));
    let other = yard.adds(yard.draft("another")).await;
    yard.is_in(other, QueueStep::Done).await;
    let TracePayload::Permission { request_id, .. } = card.payload else {
        unreachable!("a card of a permission was waited for");
    };
    let reply = UserReply::Permission {
        session_id: card.session_id,
        request_id,
        decision: PermissionDecision::AllowOnce,
        reason: None,
    };
    let written = ade_core::wire::write(&BusEvent::Reply(reply.into())).unwrap();
    yard.window.says(ToHost::Publish(1, written)).await;
    yard.is_in(asking, QueueStep::Done).await;
    assert!(yard.read("answers").contains("\"allow\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_falls_goes_on_with_its_conversation() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("this will crash")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert!(done.mended);
    assert_eq!(yard.read("heard"), "this will crash\ncontinue\n");
    let started = yard.read("started");
    let started: Vec<&str> = started.lines().collect();
    let conversation = format!("--resume c0de-{}", done.session_id.unwrap());
    assert_eq!(started.len(), 2, "{started:?}");
    assert!(!started[0].contains("--resume"), "{started:?}");
    assert!(started[1].contains(&conversation), "{started:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_falls_twice_is_left_and_its_session_says_why() {
    let mut yard = Yard::opens().await;
    fs::write(yard.at("falls-again"), "").unwrap();
    let id = yard.adds(yard.draft("this will crash")).await;
    let ended = yard.is_in(id, QueueStep::Stopped).await;
    let crashed = Cause::Crashed { code: 3 };
    assert_eq!(ended.reason, Some(QueueReason::CrashAgain(crashed.clone())));
    assert_eq!(yard.read("started").lines().count(), 2, "once more, not on");
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = ended.session_id.unwrap();
    let begun = Instant::now();
    loop {
        let known = store.session(session).unwrap();
        let trouble = known.and_then(|known| known.trouble);
        if trouble.is_some_and(|trouble| trouble.cause == crashed) {
            break;
        }
        assert!(begun.elapsed() < PATIENCE, "the session says nothing");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_finished_task_forgets_the_key() {
    let mut yard = Yard::opens().await;
    let key = format!("ghp_{}", "a1B2".repeat(9));
    let draft = QueueDraft {
        check: TaskCheck::Own(format!("test -n {key}")),
        ..yard.draft(&format!("sign in with {key}"))
    };
    let id = yard.adds(draft).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert!(yard.read("heard").contains(&key), "the agent got it whole");
    assert!(!done.text.contains(&key), "{}", done.text);
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let kept = store.queue().unwrap().pop().unwrap();
    assert!(kept.text.starts_with("sign in with"), "{}", kept.text);
    assert!(!kept.text.contains(&key), "{}", kept.text);
    let check = format!("{:?}", kept.check);
    assert!(
        !check.contains(&key) && check.contains("test -n"),
        "{check}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_that_never_began_forgets_what_the_env_holds() {
    let (folder, shop) = a_folder_with_a_shop();
    fs::write(shop.root.join(".env"), "PASSWORD=quiet-harbour-7341\n").unwrap();
    let mut yard = Yard::over(folder, shop).await;
    yard.asks(QueueDo::Pause).await;
    let id = yard
        .adds(yard.draft("sign in with quiet-harbour-7341"))
        .await;
    yard.asks(QueueDo::Stop(id)).await;
    let stopped = yard.is_in(id, QueueStep::Stopped).await;
    assert!(!stopped.text.contains("quiet-harbour"), "{}", stopped.text);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_without_git_is_worked_on_in_its_own_folder() {
    let (folder, shop) = a_folder_with_a_shop();
    fs::remove_dir_all(shop.root.join(".git")).unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("Fix the rounding")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert_eq!(done.place, TaskPlace::Main);
    assert!(yard.shop.root.join("result.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_night_does_not_begin_in_a_folder_nobody_trusts() {
    let (folder, shop) = a_folder_with_a_shop();
    let mark = folder.path().join("the command ran");
    let clean = format!("touch '{}'; cat", mark.display());
    git(&shop.root, &["config", "filter.x.clean", &clean]);
    let mut yard = Yard::over(folder, shop).await;
    for place in [TaskPlace::Main, TaskPlace::NewCopy] {
        let draft = QueueDraft {
            place,
            ..yard.draft("Fix the rounding")
        };
        let id = yard.adds(draft).await;
        let failed = yard.is_in(id, QueueStep::Failed).await;
        let Some(QueueReason::Copy(why)) = failed.reason else {
            panic!("{failed:?}");
        };
        assert!(why.contains("filter.x.clean = touch"), "{why}");
    }
    assert_eq!(yard.read("started"), "", "no agent began");
    assert!(!mark.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_setup_that_fails_ends_the_task_before_an_agent_starts() {
    let (folder, shop) = a_folder_with_a_shop();
    let run = Run {
        setup: Some("echo no such tool; exit 7".to_owned()),
        ..Run::default()
    };
    Approvals::at(folder.path())
        .approve_run(shop.id, &run)
        .unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("Fix the rounding")).await;
    let failed = yard.is_in(id, QueueStep::Failed).await;
    let Some(QueueReason::Setup(last)) = failed.reason else {
        panic!("{failed:?}");
    };
    assert!(last.contains("no such tool"), "{last}");
    assert_eq!(yard.read("started"), "");
    let main = QueueDraft {
        place: TaskPlace::Main,
        ..yard.draft("in the folder itself")
    };
    let id = yard.adds(main).await;
    yard.is_in(id, QueueStep::Done).await;
    assert!(yard.shop.root.join("result.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_check_a_person_typed_decides_and_not_the_agent() {
    let mut yard = Yard::opens().await;
    let checked = |line: &str, text: &str, yard: &Yard| QueueDraft {
        check: TaskCheck::Own(line.to_owned()),
        ..yard.draft(text)
    };
    let good = checked("grep -q total result.txt", "write the total", &yard);
    let good = yard.adds(good).await;
    yard.is_in(good, QueueStep::Done).await;
    assert!(yard.steps_of(good).contains(&QueueStep::Checking));
    let bad = checked("grep -q sum result.txt", "write no such thing", &yard);
    let bad = yard.adds(bad).await;
    let failed = yard.is_in(bad, QueueStep::Failed).await;
    assert!(matches!(failed.reason, Some(QueueReason::Checks(_))));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_leaves_in_the_middle_of_its_checks_goes_on_once() {
    let mut yard = Yard::opens().await;
    let check = "touch checking; grep -q continue result.txt || sleep 600";
    let draft = QueueDraft {
        check: TaskCheck::Own(check.to_owned()),
        ..yard.draft("this one leaves")
    };
    let id = yard.adds(draft).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert!(done.mended);
    assert_eq!(yard.read("heard"), "this one leaves\ncontinue\n");
    assert_eq!(yard.read("started").lines().count(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_that_was_stopped_takes_its_agent_along() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one holds")).await;
    yard.is_in(id, QueueStep::Working).await;
    yard.asks(QueueDo::Stop(id)).await;
    let stopped = yard.is_in(id, QueueStep::Stopped).await;
    assert_eq!(stopped.reason, Some(QueueReason::Person));
    let begun = Instant::now();
    loop {
        let window = yard.house.lets_in(WindowId::new()).await;
        if window.welcome.terminals.iter().all(|it| it.ended.is_some()) {
            break;
        }
        assert!(begun.elapsed() < PATIENCE, "its agent is still there");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_copy_nobody_looked_at_yet_is_not_given_to_the_next_task() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one commits")).await;
    let first = yard.is_in(first, QueueStep::Done).await;
    fs::write(yard.at("leave"), "").unwrap();
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = |task: &QueuedTask| store.session(task.session_id.unwrap()).unwrap();
    let begun = Instant::now();
    let left = loop {
        if let Some(known) = session(&first).filter(|known| !known.is_active()) {
            break known;
        }
        assert!(begun.elapsed() < PATIENCE, "its agent has left");
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    let second = yard.adds(yard.draft("another")).await;
    let second = yard.is_in(second, QueueStep::Done).await;
    assert_ne!(session(&second).unwrap().project_root, left.project_root);
    let kept = fs::read_to_string(left.project_root.join("kept.txt")).unwrap();
    assert_eq!(kept, "one commits\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_start_whose_session_was_not_written_begins_again() {
    let mut yard = Yard::opens().await;
    yard.asks(QueueDo::Pause).await;
    let id = yard.adds(yard.draft("two")).await;
    let shop = yard.shop.clone();
    drop(yard.window);
    let folder = yard.house.stops().await;
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let mut task = store.queue().unwrap().remove(0);
    (task.step, task.session_id) = (QueueStep::Starting, Some(SessionId::new()));
    store.keep_queued(&[task], None, None).unwrap();
    drop(store);
    let mut yard = Yard::over(folder, shop).await;
    yard.asks(QueueDo::Resume).await;
    yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("heard"), "two\n", "once");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_left_goes_on_with_what_waited() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one holds")).await;
    yard.is_in(first, QueueStep::Working).await;
    yard.asks(QueueDo::Set {
        at_once: Some(1),
        reserve: None,
    })
    .await;
    let second = yard.adds(yard.draft("two")).await;
    let shop = yard.shop.clone();
    drop(yard.window);
    let folder = yard.house.stops().await;
    fs::write(folder.path().join("let-go"), "").unwrap();
    let mut yard = Yard::over(folder, shop).await;
    yard.is_in(first, QueueStep::Done).await;
    yard.is_in(second, QueueStep::Done).await;
    let heard = yard.read("heard");
    let heard: Vec<&str> = heard.lines().collect();
    assert_eq!(heard, ["one holds", "continue", "two"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn who_was_stopped_by_the_person_goes_on_when_the_person_says_so() {
    let mut yard = Yard::opens().await;
    fs::write(yard.at("holds-on"), "").unwrap();
    let id = yard.adds(yard.draft("this will crash")).await;
    let went_on = |task: &QueuedTask| task.mended && task.step == QueueStep::Working;
    yard.until("it to go on after its fall", went_on).await;
    let shop = yard.shop.clone();
    yard.asks(QueueDo::WaitForThePerson).await;
    drop(yard.window);
    let folder = yard.house.stops().await;
    let kept = Store::open(&folder.path().join("usta.db")).unwrap();
    assert!(kept.queue_rules().unwrap().paused);
    fs::remove_file(folder.path().join("holds-on")).unwrap();
    let mut yard = Yard::over(folder, shop).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(
        yard.read("heard"),
        "this will crash\ncontinue\n",
        "nobody asked"
    );
    yard.asks(QueueDo::Resume).await;
    yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("heard"), "this will crash\ncontinue\ncontinue\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_reserve_stops_a_task_in_the_middle_until_the_person_spends_it() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("this uses the plan")).await;
    let kept = yard.is_in(id, QueueStep::Limited).await;
    assert_eq!(kept.reason, Some(QueueReason::Reserve));
    assert!(kept.continue_at.is_some(), "the reset is known");
    let other = yard.adds(yard.draft("another")).await;
    let waits = |task: &QueuedTask| task.id == other && task.reason == Some(QueueReason::Reserve);
    yard.until("a new one to wait as well", waits).await;
    yard.asks(QueueDo::SpendReserve).await;
    yard.is_in(id, QueueStep::Done).await;
    yard.is_in(other, QueueStep::Done).await;
    let heard = yard.read("heard");
    assert!(heard.starts_with("this uses the plan\n"), "{heard}");
    assert_eq!(heard.matches("continue\n").count(), 1, "{heard}");
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let runs = store.runs_of(id).unwrap();
    let spent: Vec<Option<f64>> = runs.iter().map(|run| run.dollars).collect();
    assert_eq!(spent, [Some(0.25), Some(0.5)], "one agent, two parts");
}
