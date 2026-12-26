use std::fs;
use std::path::PathBuf;

use ade_core::{
    Folder, GroupState, Kept, QueueDo, QueueStep, Store, Variant, VariantGroup, VariantGroupId,
    VariantsDo, WhyStays, time,
};
use chrono::TimeDelta;

use crate::variants::{folder_of, git, is_judged, ways};
use crate::yard::Yard;

const DAYS: fn(i64) -> TimeDelta = TimeDelta::days;

pub async fn asks(yard: &mut Yard, wants: VariantsDo) {
    yard.asks(QueueDo::Variants(wants)).await;
}

pub fn others_are_kept(group: &VariantGroup) -> bool {
    group.is_decided() && group.others().all(|other| other.kept.is_some())
}

async fn judged(yard: &mut Yard, hints: &[&str]) -> VariantGroup {
    let draft = ways(yard, "Fix the total", hints);
    yard.tries(draft).await;
    yard.until_ways("the judgement", is_judged).await
}

pub async fn takes(yard: &mut Yard, group: VariantGroupId, no: u8) -> VariantGroup {
    asks(yard, VariantsDo::Take { group, no }).await;
    yard.until_ways("the others to be kept", others_are_kept)
        .await
}

pub async fn decided(yard: &mut Yard, hints: &[&str], no: u8) -> VariantGroup {
    let group = judged(yard, hints).await.id;
    takes(yard, group, no).await
}

pub fn kept_of(group: &VariantGroup, no: u8) -> Kept {
    group.variant(no).unwrap().kept.clone().unwrap()
}

pub async fn stands_up_again(yard: Yard, change: impl Fn(&mut VariantGroup)) -> Yard {
    let shop = yard.shop.clone();
    drop(yard.window);
    let folder = yard.house.stops().await;
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    for mut group in store.variant_groups().unwrap() {
        change(&mut group);
        store.keep_variants(&group).unwrap();
    }
    drop(store);
    Yard::over(folder, shop).await
}

pub async fn days_later(yard: Yard, days: i64, change: impl Fn(&Yard)) -> Yard {
    change(&yard);
    let passes = |group: &mut VariantGroup| {
        for variant in &mut group.variants {
            if let Some(kept) = &mut variant.kept {
                kept.leaves_at -= DAYS(days);
            }
            if let Folder::Gone(at) = &mut variant.folder {
                *at -= DAYS(days);
            }
        }
    };
    stands_up_again(yard, passes).await
}

pub fn is_gone(group: &VariantGroup) -> bool {
    matches!(group.variant(1).unwrap().folder, Folder::Gone(_))
}

pub fn folder(yard: &Yard, variant: &Variant) -> PathBuf {
    folder_of(yard, variant.session)
}

#[tokio::test(flavor = "multi_thread")]
async fn who_is_taken_goes_on_and_the_others_are_closed_with_their_copies_whole() {
    let mut yard = Yard::opens().await;
    let before = time::now();
    let group = decided(&mut yard, &["", "", ""], 2).await;
    assert_eq!((group.state, group.chosen), (GroupState::Chosen, Some(2)));
    let until = group.keep_until.unwrap();
    assert!(until >= before + DAYS(7) && until <= time::now() + DAYS(7));
    let store = Store::open(&yard.at("usta.db")).unwrap();
    for variant in &group.variants {
        let known = folder(&yard, variant).join("result.txt");
        assert!(known.is_file(), "no copy is touched");
        let is_active = || store.session(variant.session).unwrap().unwrap().is_active();
        let begun = std::time::Instant::now();
        while Some(variant.no) != group.chosen && is_active() {
            assert!(
                begun.elapsed().as_secs() < 20,
                "{} is not closed",
                variant.no
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }
    let kept = kept_of(&group, 1);
    assert_eq!(kept.leaves_at, group.keep_until.unwrap());
    assert!(kept.left_out.is_empty() && kept.branch.is_some());
    assert_eq!(group.variant(2).unwrap().kept, None);
    asks(&mut yard, VariantsDo::TakeNone(group.id)).await;
    let (id, no) = (group.id, 2);
    asks(&mut yard, VariantsDo::TakeAway { group: id, no }).await;
    asks(&mut yard, VariantsDo::Rethink(group.id)).await;
    let is_open = |group: &VariantGroup| group.state == GroupState::Ready;
    yard.until_ways("the choice to be open", is_open).await;
    let told = yard.ways_told();
    let is_lost = |group: &VariantGroup| group.state == GroupState::None;
    assert!(!told.iter().any(is_lost), "a late word loses nobody");
    assert!(folder(&yard, group.variant(2).unwrap()).is_dir());
}

#[tokio::test(flavor = "multi_thread")]
async fn on_the_eighth_day_untouched_copies_leave_and_come_back_byte_for_byte() {
    let mut yard = Yard::opens().await;
    let group = decided(&mut yard, &["one", "two"], 2).await;
    let lost = folder(&yard, group.variant(1).unwrap());
    let taken = folder(&yard, group.variant(2).unwrap());
    let mut yard = days_later(yard, 6, |_| {}).await;
    let same = yard.until_ways("the group to be told", |_| true).await;
    assert_eq!(same.variant(1).unwrap().folder, Folder::Here);
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    assert!(lost.is_dir(), "not sooner than its day");
    let mut yard = days_later(yard, 2, |_| {}).await;
    let gone = yard.until_ways("the copy to leave", is_gone).await;
    assert!(!lost.exists());
    assert!(taken.join("result.txt").is_file(), "the taken one stays");
    let branch = kept_of(&gone, 1).branch.unwrap();
    assert_ne!(git(&yard.shop.root, &["branch", "--list", &branch]), "");
    asks(&mut yard, VariantsDo::Rethink(group.id)).await;
    let refused = yard.ways_told();
    assert_eq!(refused.last().unwrap().chosen, Some(2), "one is left");
    let back = VariantsDo::Take {
        group: group.id,
        no: 1,
    };
    asks(&mut yard, back).await;
    let is_back = |group: &VariantGroup| group.chosen == Some(1);
    yard.until_ways("the first to be taken", is_back).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = group.variant(1).unwrap().session;
    let begun = std::time::Instant::now();
    let result = loop {
        let root = store.session(session).unwrap().unwrap().project_root;
        if let Ok(text) = fs::read_to_string(root.join("result.txt")) {
            break text;
        }
        assert!(begun.elapsed().as_secs() < 20, "its folder is not back");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    };
    assert_eq!(result, "Fix the total\n\none\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_cannot_be_saved_or_was_changed_stays_and_says_why() {
    let mut yard = Yard::opens().await;
    fs::write(yard.shop.root.join(".gitignore"), "*.db\n").unwrap();
    git(&yard.shop.root, &["add", "."]);
    git(&yard.shop.root, &["commit", "-qm", "ignore"]);
    let group = decided(&mut yard, &["one", "two", "three"], 3).await;
    let folders = [1, 2].map(|no| folder(&yard, group.variant(no).unwrap()));
    let change = |_: &Yard| {
        fs::write(folders[0].join("notes.db"), "only here\n").unwrap();
        fs::write(folders[1].join("result.txt"), "by hand\n").unwrap();
    };
    let mut yard = days_later(yard, 8, change).await;
    let stay = |group: &VariantGroup| {
        let mut others = group.others();
        others.all(|it| matches!(it.folder, Folder::Stays(_)))
    };
    let held = yard.until_ways("both to stay", stay).await;
    let why = |no| held.variant(no).unwrap().folder.clone();
    let own = WhyStays::OwnFiles(vec!["notes.db".to_owned()]);
    assert_eq!(why(1), Folder::Stays(own));
    assert_eq!(why(2), Folder::Stays(WhyStays::Changed));
    assert!(folders.iter().all(|folder| folder.is_dir()));
    let (group, no) = (group.id, 1);
    asks(&mut yard, VariantsDo::TakeAway { group, no }).await;
    let left = VariantsDo::LeaveToThePerson { group, no: 2 };
    asks(&mut yard, left).await;
    let is_so = |group: &VariantGroup| {
        let own = &group.variant(2).unwrap().folder;
        is_gone(group) && *own == Folder::WithThePerson
    };
    yard.until_ways("both answers to be done", is_so).await;
    assert!(!folders[0].exists());
    let mine = fs::read_to_string(folders[1].join("result.txt")).unwrap();
    assert_eq!(mine, "by hand\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_program_left_in_a_copy_puts_it_off_by_a_day() {
    let mut yard = Yard::opens().await;
    let group = decided(&mut yard, &["one", "two"], 2).await;
    let lost = folder(&yard, group.variant(1).unwrap());
    let mut server = std::process::Command::new("/bin/sleep");
    let mut server = server.arg("600").current_dir(&lost).spawn().unwrap();
    let mut yard = days_later(yard, 8, |_| {}).await;
    let tomorrow = time::now() + TimeDelta::hours(23);
    let is_put_off = |group: &VariantGroup| kept_of(group, 1).leaves_at > tomorrow;
    let later = yard.until_ways("it to be put off", is_put_off).await;
    server.kill().unwrap();
    server.wait().unwrap();
    assert_eq!(later.variant(1).unwrap().folder, Folder::Here);
    assert!(lost.join("result.txt").is_file());
    let mut yard = days_later(yard, 1, |_| {}).await;
    yard.until_ways("the copy to leave", is_gone).await;
    assert!(!lost.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn thirty_days_after_it_left_nothing_of_a_variant_is_kept() {
    let mut yard = Yard::opens().await;
    let group = decided(&mut yard, &["one", "two"], 2).await;
    let kept = kept_of(&group, 1);
    assert!(kept.made_its_branch);
    let branch = kept.branch.unwrap();
    let mut yard = days_later(yard, 8, |_| {}).await;
    yard.until_ways("the copy to leave", is_gone).await;
    let yard = days_later(yard, 31, |_| {}).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let begun = std::time::Instant::now();
    while !store.variant_groups().unwrap().is_empty() {
        assert!(begun.elapsed().as_secs() < 20, "the group is not forgotten");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(git(&yard.shop.root, &["branch", "--list", &branch]), "");
    let taken = folder(&yard, group.variant(2).unwrap());
    assert!(taken.join("result.txt").is_file(), "the taken one stays");
}

#[tokio::test(flavor = "multi_thread")]
async fn who_thinks_again_takes_another_and_the_rest_keep_their_day() {
    let mut yard = Yard::opens().await;
    let first = decided(&mut yard, &["one", "two", "three"], 2).await;
    asks(&mut yard, VariantsDo::Rethink(first.id)).await;
    let is_open = |group: &VariantGroup| group.state == GroupState::Ready;
    yard.until_ways("the choice to be open", is_open).await;
    let take = VariantsDo::Take {
        group: first.id,
        no: 1,
    };
    asks(&mut yard, take).await;
    let is_so = |group: &VariantGroup| group.chosen == Some(1) && others_are_kept(group);
    let second = yard.until_ways("another to be taken", is_so).await;
    let day = |group: &VariantGroup| kept_of(group, 3).leaves_at;
    assert_eq!(day(&second), day(&first), "the third keeps its day");
    assert_eq!(second.keep_until, first.keep_until);
    assert!(kept_of(&second, 2).leaves_at >= day(&first));
    assert_eq!(second.variant(1).unwrap().kept, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn none_is_taken_and_who_still_works_is_stopped() {
    let mut yard = Yard::opens().await;
    let draft = ways(&yard, "Fix the total", &["", "holds"]);
    let group = yard.tries(draft).await.id;
    let one_works = |group: &VariantGroup| {
        let steps = crate::variants::steps(group);
        steps == [QueueStep::Done, QueueStep::Working]
    };
    yard.until_ways("one to work on", one_works).await;
    let refused = VariantsDo::Take { group, no: 2 };
    asks(&mut yard, refused).await;
    asks(&mut yard, VariantsDo::TakeNone(group)).await;
    let is_so = |group: &VariantGroup| group.state == GroupState::None && others_are_kept(group);
    let none = yard.until_ways("both to be kept", is_so).await;
    assert_eq!(none.chosen, None);
    assert_eq!(none.variants[1].course.step, QueueStep::Stopped);
}
