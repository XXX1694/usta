use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ade_core::{
    BusEvent, GroupHeld, GroupState, ModelChoice, NoPicture, PermissionDecision, QueueDo,
    QueueReason, QueueStep, QueuedTask, SessionId, Store, TaskCheck, TracePayload, UserReply,
    VariantChecks, VariantDraft, VariantGroup, VariantPicture, VariantsDo, VariantsDraft,
};
use ade_git::{CommitId, Pool, Wanted};
use ade_host::wire::ToHost;
use uuid::Uuid;

use crate::yard::{Yard, a_folder_with_a_shop};

pub fn way(hint: &str) -> VariantDraft {
    VariantDraft {
        hint: hint.to_owned(),
        ..VariantDraft::default()
    }
}

pub fn ways(yard: &Yard, text: &str, hints: &[&str]) -> VariantsDraft {
    VariantsDraft::new(yard.shop.id, text, hints.iter().map(|hint| way(hint)))
}

pub fn git(folder: &std::path::Path, args: &[&str]) -> String {
    let done = Command::new("git").current_dir(folder).args(args).output();
    let done = done.unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

pub fn folder_of(yard: &Yard, session: SessionId) -> PathBuf {
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let begun = std::time::Instant::now();
    loop {
        if let Some(known) = store.session(session).unwrap() {
            return known.project_root;
        }
        assert!(begun.elapsed().as_secs() < 20, "its session is not written");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub fn is_judged(group: &VariantGroup) -> bool {
    group.state == GroupState::Ready && group.is_judged
}

pub fn steps(group: &VariantGroup) -> Vec<QueueStep> {
    let all = group.variants.iter();
    all.map(|variant| variant.course.step).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn three_ways_begin_at_one_commit_each_in_a_copy_of_its_own() {
    let mut yard = Yard::opens().await;
    let mut draft = ways(&yard, "Fix the total", &["", "Keep the names", ""]);
    draft.each[2].model = ModelChoice::Haiku;
    let group = yard.tries(draft).await;
    fs::write(yard.shop.root.join("later.txt"), "later\n").unwrap();
    git(&yard.shop.root, &["add", "."]);
    git(&yard.shop.root, &["commit", "-qm", "the branch goes on"]);
    let ready = yard.until_ways("all of them to end", is_judged).await;
    assert_eq!(steps(&ready), [QueueStep::Done; 3]);
    assert_eq!(ready.base_name.as_deref(), Some("main"));
    let mut folders = Vec::new();
    for variant in &group.variants {
        let folder = folder_of(&yard, variant.session);
        assert_eq!(git(&folder, &["rev-parse", "HEAD"]), group.base);
        folders.push(folder);
    }
    folders.sort();
    folders.dedup();
    assert_eq!(folders.len(), 3, "a copy for each");
    let heard = yard.read("heard");
    assert_eq!(heard.matches("Fix the total\n").count(), 3, "{heard}");
    assert_eq!(heard.matches("Keep the names\n").count(), 1, "{heard}");
    let started = yard.read("started");
    assert_eq!(started.matches("--model haiku").count(), 1, "{started}");
    assert_eq!(started.matches("--model opus").count(), 2, "{started}");
}

#[tokio::test(flavor = "multi_thread")]
async fn without_a_copy_for_each_none_of_them_begins() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one")).await;
    let first = yard.is_in(first, QueueStep::Done).await;
    let taken = folder_of(&yard, first.session_id.unwrap());
    let home = taken.parent().unwrap();
    for number in 2..=11 {
        fs::create_dir(home.join(format!("slot-{number}"))).unwrap();
    }
    let draft = ways(&yard, "Fix the total", &["", "", ""]);
    yard.tries(draft).await;
    let held = |group: &VariantGroup| group.held.is_some();
    let group = yard.until_ways("the reason", held).await;
    let few = GroupHeld::NoCopies { needed: 3, free: 1 };
    assert_eq!(group.held, Some(few));
    assert_eq!(steps(&group), [QueueStep::Waiting; 3]);
    assert!(!group.has_copies);
    let branches = git(&yard.shop.root, &["branch", "--list", "task/*"]);
    assert_eq!(branches.lines().count(), 1, "only that of the first task");
    yard.asks(QueueDo::Variants(VariantsDo::Remove(group.id)))
        .await;
    let gone = |task: &QueuedTask| task.id == group.variants[0].task;
    yard.until("the task to have been there", gone).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let begun = std::time::Instant::now();
    while !store.variant_groups().unwrap().is_empty() || store.queue().unwrap().len() > 1 {
        assert!(begun.elapsed().as_secs() < 20, "the group is not removed");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn who_falls_does_not_hold_the_others_up() {
    let mut yard = Yard::opens().await;
    fs::write(yard.at("falls-again"), "").unwrap();
    let draft = ways(&yard, "Fix the total", &["", "crash here", ""]);
    yard.tries(draft).await;
    let ready = yard.until_ways("all of them to end", is_judged).await;
    let expected = [QueueStep::Done, QueueStep::Stopped, QueueStep::Done];
    assert_eq!(steps(&ready), expected);
    let fell = &ready.variants[1].proof;
    assert_eq!(fell.ended, Some(QueueStep::Stopped));
    let crashed = matches!(fell.reason, Some(QueueReason::CrashAgain(_)));
    assert!(crashed, "{:?}", fell.reason);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_fell_between_two_copies_makes_the_rest_and_says_each_text_once() {
    let (folder, shop) = a_folder_with_a_shop();
    let head = git(&shop.root, &["rev-parse", "HEAD"]);
    let hints = ["first", "second", "third"];
    let draft = VariantsDraft::new(shop.id, "Fix the total", hints.map(way));
    let id = ade_core::VariantGroupId::from_uuid(Uuid::now_v7());
    let base = (head.clone(), Some("main".to_owned()));
    let (group, tasks) = VariantGroup::of(id, &draft, base, 0, ade_core::time::now());
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    store.begin_variants(&group, &tasks).unwrap();
    drop(store);
    let home = folder.path().canonicalize().unwrap().join("worktrees");
    let pool = Pool::new(&shop.root, &home, 12).unwrap();
    let wanted = |variant: &ade_core::Variant| Wanted {
        holder: variant.session.to_string(),
        branch: format!("task/{}", variant.no),
    };
    let two: Vec<Wanted> = group.variants.iter().take(2).map(wanted).collect();
    let start = CommitId::parse(&head).unwrap();
    pool.acquire_together(&two, &start, &[]).unwrap();
    let mut yard = Yard::over(folder, shop).await;
    yard.asks(QueueDo::Resume).await;
    let ready = yard.until_ways("all of them to end", is_judged).await;
    assert_eq!(steps(&ready), [QueueStep::Done; 3]);
    let heard = yard.read("heard");
    for hint in hints {
        assert_eq!(heard.matches(hint).count(), 1, "{heard}");
    }
    assert_eq!(pool.slots().unwrap().len(), 3, "and no copy too many");
}

#[tokio::test(flavor = "multi_thread")]
async fn begun_by_hand_all_go_at_once_and_the_queue_begins_nothing_new() {
    let mut yard = Yard::opens().await;
    for text in ["one holds", "two holds"] {
        let id = yard.adds(yard.draft(text)).await;
        yard.is_in(id, QueueStep::Working).await;
    }
    let draft = ways(&yard, "Fix the total", &["holds a", "holds b", "holds c"]);
    yard.tries(draft).await;
    let all_work = |group: &VariantGroup| steps(group) == [QueueStep::Working; 3];
    yard.until_ways("all three to work", all_work).await;
    let next = yard.adds(yard.draft("next")).await;
    let waits = |task: &QueuedTask| task.id == next && task.reason == Some(QueueReason::Places);
    yard.until("the queue to wait", waits).await;
    fs::write(yard.at("let-go"), "").unwrap();
    yard.until_ways("all of them to end", is_judged).await;
    yard.is_in(next, QueueStep::Done).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn every_line_of_the_comparison_comes_from_its_own_source() {
    let mut yard = Yard::opens().await;
    let hints = ["costs more", "weakens and is broken", "asks first"];
    let mut draft = ways(&yard, "Fix the total", &hints);
    draft.check = TaskCheck::Own("! grep -q broken result.txt".to_owned());
    yard.tries(draft).await;
    let card = yard.shows_a_card().await;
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
    let ready = yard.until_ways("the judgement", is_judged).await;
    let [first, second, third] = &ready.variants[..] else {
        panic!("three were tried");
    };
    for variant in &ready.variants {
        assert_eq!(variant.proof.said.as_deref(), Some("It is done"));
        assert_eq!(variant.proof.ended, Some(QueueStep::Done));
        assert!(variant.course.worked().num_milliseconds() > 0);
        let same = VariantPicture::Missing(NoPicture::ScreensDidNotChange);
        assert_eq!(variant.proof.picture, same);
    }
    assert!(first.proof.checks.passed() && third.proof.checks.passed());
    let fell = second.proof.checks.fell().unwrap();
    assert_eq!(fell.how, "exit code 1");
    assert_eq!(first.proof.dollars, Some(0.5));
    assert_eq!(second.proof.dollars, None, "nothing was told");
    let files = |variant: &ade_core::Variant| variant.proof.size.unwrap().files;
    assert_eq!((files(first), files(second)), (1, 2), "a new file counts");
    assert_eq!(second.proof.touched.tests, 1);
    assert!(first.proof.touched.is_nothing());
    assert_eq!((first.course.asked, third.course.asked), (0, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn without_checks_nothing_says_that_they_passed() {
    let mut yard = Yard::opens().await;
    let draft = ways(&yard, "Fix the total", &["", ""]);
    yard.tries(draft).await;
    let ready = yard.until_ways("the judgement", is_judged).await;
    for variant in &ready.variants {
        assert_eq!(variant.proof.checks, VariantChecks::NoneChosen);
    }
    let mut draft = ways(&yard, "Fix it again", &["", ""]);
    draft.check = TaskCheck::Project;
    yard.tries(draft).await;
    let ready = yard.until_ways("the judgement", is_judged).await;
    for variant in &ready.variants {
        assert_eq!(variant.proof.checks, VariantChecks::NoneApproved);
    }
}
