use std::fs;

use ade_core::{
    BusEvent, Folder, GroupState, TaskCheck, VariantChecks, VariantGroup, VariantsDo, time,
};
use ade_git::Pool;
use ade_host::wire::ToHost;

use crate::variants::{git, is_judged, ways};
use crate::variants_later::{
    asks, days_later, decided, folder, is_gone, kept_of, stands_up_again, takes,
};
use crate::yard::Yard;

const PIECE: std::time::Duration = std::time::Duration::from_millis(20);

async fn types(yard: &mut Yard, group: &VariantGroup, no: u8, words: &str) {
    let session = group.variant(no).unwrap().session;
    let terminal = yard.terminal_of(session).await.expect("its agent stands");
    let words = format!("{words}\r").into_bytes();
    yard.window.says(ToHost::Input(terminal, words)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_turn_lets_the_old_proof_go_and_is_judged_anew() {
    let mut yard = Yard::opens().await;
    let mut draft = ways(&yard, "Fix the total", &["one", "two"]);
    draft.check = TaskCheck::Own("! grep -q broken result.txt".to_owned());
    yard.tries(draft).await;
    let first = yard.until_ways("the judgement", is_judged).await;
    let has_passed = |group: &VariantGroup, no| group.variant(no).unwrap().proof.checks.passed();
    assert!(has_passed(&first, 1) && has_passed(&first, 2));
    types(&mut yard, &first, 1, "it broods and is broken").await;
    let is_let_go = |group: &VariantGroup| {
        let proof = &group.variant(1).unwrap().proof;
        !group.is_judged && proof.checks == VariantChecks::NotYet && proof.size.is_none()
    };
    let open = yard.until_ways("the old proof to go", is_let_go).await;
    assert_eq!(open.variant(1).unwrap().proof.said, None, "nor its words");
    assert!(has_passed(&open, 2), "the other did nothing new");
    fs::write(yard.at("let-go"), "").unwrap();
    let again = yard.until_ways("a second judgement", is_judged).await;
    let proof = &again.variant(1).unwrap().proof;
    assert!(proof.checks.fell().is_some(), "{proof:?}");
    assert_eq!(proof.size.unwrap().files, 1);
    assert_eq!(proof.said.as_deref(), Some("It is done"));
    assert!(has_passed(&again, 2));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_return_that_broke_off_is_finished_by_the_next_take() {
    let mut yard = Yard::opens().await;
    let group = decided(&mut yard, &["one", "two"], 2).await;
    let kept = kept_of(&group, 1);
    let mut yard = days_later(yard, 8, |_| {}).await;
    yard.until_ways("the copy to leave", is_gone).await;
    let home = yard.house.folder.path().canonicalize().unwrap();
    let pool = Pool::new(&yard.shop.root, &home.join("worktrees"), 12).unwrap();
    let holder = group.variant(1).unwrap().session.to_string();
    let branch = kept.branch.as_deref().unwrap();
    let begun = pool.acquire(&holder, branch, &group.base, &[]).unwrap();
    assert!(!begun.path.join("result.txt").exists(), "it broke off here");
    let fell = |group: &mut VariantGroup| {
        group.variant_mut(1).unwrap().folder = Folder::ComesBack(time::now());
    };
    let mut yard = stands_up_again(yard, fell).await;
    let is_told = |group: &VariantGroup| {
        let folder = &group.variant(1).unwrap().folder;
        matches!(folder, Folder::NotBack(_))
    };
    yard.until_ways("the window to hear of it", is_told).await;
    let (id, no) = (group.id, 1);
    asks(&mut yard, VariantsDo::Take { group: id, no }).await;
    let is_taken = |group: &VariantGroup| group.chosen == Some(1);
    let taken = yard.until_ways("the first to be taken", is_taken).await;
    let result = fs::read_to_string(begun.path.join("result.txt")).unwrap();
    assert_eq!(result, "Fix the total\n\none\n");
    assert_eq!(taken.variant(1).unwrap().folder, Folder::Here);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_branch_of_the_person_outlives_the_variant_that_stood_on_it() {
    let mut yard = Yard::opens().await;
    let draft = ways(&yard, "Fix the total", &["one", "two"]);
    yard.tries(draft).await;
    let group = yard.until_ways("the judgement", is_judged).await;
    let copy = folder(&yard, group.variant(1).unwrap());
    git(&yard.shop.root, &["branch", "feature-x"]);
    git(&copy, &["switch", "-q", "feature-x"]);
    let group = takes(&mut yard, group.id, 2).await;
    let kept = kept_of(&group, 1);
    assert_eq!(kept.branch.as_deref(), Some("feature-x"));
    assert!(!kept.made_its_branch);
    let mut yard = days_later(yard, 8, |_| {}).await;
    yard.until_ways("the copy to leave", is_gone).await;
    let yard = days_later(yard, 31, |_| {}).await;
    let store = ade_core::Store::open(&yard.at("usta.db")).unwrap();
    let begun = std::time::Instant::now();
    while !store.variant_groups().unwrap().is_empty() {
        assert!(begun.elapsed().as_secs() < 20, "the group is not forgotten");
        tokio::time::sleep(PIECE).await;
    }
    let left = git(&yard.shop.root, &["branch", "--list", "feature-x"]);
    assert_eq!(left, "feature-x");
}

#[tokio::test(flavor = "multi_thread")]
async fn when_the_taken_chat_is_deleted_another_variant_is_taken() {
    let mut yard = Yard::opens().await;
    let group = decided(&mut yard, &["one", "two"], 2).await;
    let taken = group.variant(2).unwrap().session;
    yard.house.bus.publish(BusEvent::SessionDeleted(taken));
    let is_open = |group: &VariantGroup| group.state == GroupState::Gone;
    yard.until_ways("the chat to be gone", is_open).await;
    let (id, no) = (group.id, 1);
    asks(&mut yard, VariantsDo::Take { group: id, no }).await;
    let is_taken = |group: &VariantGroup| group.state == GroupState::Chosen;
    let second = yard.until_ways("the first to be taken", is_taken).await;
    assert_eq!(second.chosen, Some(1));
    assert_eq!(second.variant(1).unwrap().kept, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn snapping_one_group_again_does_not_break_the_judgement_of_another() {
    let mut yard = Yard::opens().await;
    let draft = ways(&yard, "Fix the total", &["one", "two"]);
    yard.tries(draft).await;
    let first = yard.until_ways("the first judgement", is_judged).await;
    let (ran, goes) = (yard.at("ran"), yard.at("goes"));
    let mut draft = ways(&yard, "Fix the table", &["three", "four"]);
    draft.check = TaskCheck::Own(format!(
        "echo ran >> '{}'; while [ ! -e '{}' ]; do sleep 0.05; done",
        ran.display(),
        goes.display()
    ));
    let second = yard.tries(draft).await.id;
    let is_checked = |group: &VariantGroup| group.id == second && group.judging.is_some();
    yard.until_ways("the second to be checked", is_checked)
        .await;
    let again = VariantsDo::SnapAgain {
        group: first.id,
        page: None,
    };
    asks(&mut yard, again).await;
    tokio::time::sleep(PIECE * 25).await;
    fs::write(&goes, "").unwrap();
    let is_over = |group: &VariantGroup| group.id == second && is_judged(group);
    yard.until_ways("the second judgement", is_over).await;
    assert_eq!(yard.read("ran"), "ran\nran\n", "each was checked once");
}
