use chrono::{DateTime, TimeDelta, Utc};

use super::*;
use crate::ids::{ProjectId, VariantGroupId};
use crate::model::{Effort, ModelChoice};
use crate::queue::{DraftRefused, QueueStep, QueuedTask, TaskCheck, TaskPlace};
use crate::session::PermissionMode;
use crate::time;

fn way(model: ModelChoice, hint: &str) -> VariantDraft {
    VariantDraft {
        model,
        effort: Effort::High,
        hint: hint.to_owned(),
    }
}

fn three() -> VariantsDraft {
    let each = [
        way(ModelChoice::Opus, ""),
        way(ModelChoice::Opus, " Keep the old names "),
        way(ModelChoice::Fable, ""),
    ];
    VariantsDraft::new(ProjectId::new(), "Fix the rounding", each)
}

fn made(at: DateTime<Utc>) -> (VariantGroup, Vec<QueuedTask>) {
    let base = ("7c2e91a0d4f0a1b2c3d4".to_owned(), Some("main".to_owned()));
    VariantGroup::of(VariantGroupId::new(), &three(), base, 4, at)
}

fn ended(at: DateTime<Utc>) -> VariantGroup {
    let (mut group, _) = made(at);
    for variant in &mut group.variants {
        variant.course = variant.course.clone().goes(QueueStep::Done, at);
    }
    group.state = GroupState::Ready;
    group
}

#[test]
fn a_group_makes_one_task_for_each_way_and_tells_nobody_of_the_others() {
    let (group, tasks) = made(time::now());
    let texts: Vec<&str> = tasks.iter().map(|task| task.text.as_str()).collect();
    let hinted = "Fix the rounding\n\nKeep the old names";
    assert_eq!(texts, ["Fix the rounding", hinted, "Fix the rounding"]);
    for (task, variant) in tasks.iter().zip(&group.variants) {
        assert_eq!((task.id, task.model), (variant.task, variant.model));
        assert_eq!(
            (task.place, &task.check),
            (TaskPlace::NewCopy, &TaskCheck::None)
        );
    }
    let places: Vec<u32> = tasks.iter().map(|task| task.position).collect();
    assert_eq!(places, [4, 5, 6]);
    assert_eq!(group.short_base(), "7c2e91a");
    assert_eq!(group.holds().count(), 3);
}

#[test]
fn a_draft_that_cannot_be_compared_is_refused_with_its_reason() {
    let refused = |change: fn(&mut VariantsDraft)| {
        let mut draft = three();
        change(&mut draft);
        draft.fits()
    };
    assert_eq!(three().fits(), Ok(()));
    type Change = fn(&mut VariantsDraft);
    let cases: [(Change, DraftRefused); 6] = [
        (|it| it.text = " \n".to_owned(), DraftRefused::Empty),
        (
            |it| it.check = TaskCheck::Own(" ".to_owned()),
            DraftRefused::NoCheck,
        ),
        (|it| it.each.truncate(1), DraftRefused::HowManyVariants),
        (
            |it| it.each.resize(5, VariantDraft::default()),
            DraftRefused::HowManyVariants,
        ),
        (
            |it| it.each[0].hint = "й".repeat(LONGEST_HINT + 1),
            DraftRefused::LongHint,
        ),
        (
            |it| it.mode = PermissionMode::Plan,
            DraftRefused::NoPlansInVariants,
        ),
    ];
    for (change, why) in cases {
        assert_eq!(refused(change), Err(why));
    }
    let same = |it: &mut VariantsDraft| it.each = vec![VariantDraft::default(); 2];
    assert_eq!(refused(same), Ok(()), "two of the same are an answer too");
}

#[test]
fn time_at_work_is_counted_apart_from_the_time_somebody_was_waited_for() {
    let at = time::now();
    let after = |minutes| at + TimeDelta::minutes(minutes);
    let course = [
        (QueueStep::Preparing, 5),
        (QueueStep::Working, 6),
        (QueueStep::Asked, 16),
        (QueueStep::Working, 22),
        (QueueStep::Limited, 30),
        (QueueStep::Working, 90),
        (QueueStep::Asked, 91),
        (QueueStep::Done, 92),
        (QueueStep::Done, 95),
    ]
    .into_iter()
    .fold(Course::begins(at), |course, (step, minute)| {
        course.goes(step, after(minute))
    });
    assert_eq!(course.worked(), TimeDelta::minutes(1 + 10 + 8 + 1));
    assert_eq!(course.waited_for_the_person(), TimeDelta::minutes(6 + 1));
    assert_eq!(course.waited_for_the_plan(), TimeDelta::minutes(60));
    assert_eq!(course.asked, 2);
    let back = course.clone().goes(QueueStep::Working, at);
    let back = back.goes(QueueStep::Done, at - TimeDelta::hours(3));
    assert_eq!(back.worked(), course.worked(), "a clock that went back");
}

#[test]
fn who_is_taken_goes_on_and_the_others_lie_for_seven_days() {
    let at = time::now();
    let mut group = ended(at);
    assert!(!group.takes(Some(7), at), "there is no such variant");
    assert!(group.takes(Some(2), at));
    assert_eq!((group.state, group.chosen), (GroupState::Chosen, Some(2)));
    assert_eq!(group.keep_until, Some(at + TimeDelta::days(7)));
    let others: Vec<u8> = group.others().map(|variant| variant.no).collect();
    assert_eq!(others, [1, 3]);
    let held: Vec<_> = group.holds().collect();
    let expected = [group.variants[0].session, group.variants[2].session];
    assert_eq!(
        held, expected,
        "the one that goes on is an ordinary session"
    );
}

#[test]
fn who_thinks_again_keeps_the_day_of_the_others() {
    let at = time::now();
    let mut group = ended(at);
    group.takes(Some(2), at);
    let day_three = at + TimeDelta::days(3);
    assert!(group.thinks_again());
    assert_eq!((group.state, group.chosen), (GroupState::Ready, None));
    assert!(group.takes(Some(1), day_three));
    assert_eq!(group.keep_until, Some(at + TimeDelta::days(7)));
    for no in [2, 3] {
        group.variant_mut(no).unwrap().folder = Folder::Gone(day_three);
    }
    assert!(!group.thinks_again(), "there is nothing left to think of");
}

#[test]
fn when_the_taken_chat_is_deleted_another_may_still_be_taken() {
    let at = time::now();
    let mut group = ended(at);
    group.takes(Some(2), at);
    group.state = GroupState::Gone;
    assert!(!group.takes(Some(2), at), "its chat is no more");
    assert!(!group.takes(None, at));
    assert!(group.takes(Some(1), at));
    assert_eq!((group.state, group.chosen), (GroupState::Chosen, Some(1)));
}

#[test]
fn a_copy_that_comes_back_is_held_until_it_is_whole() {
    let at = time::now();
    let mut group = ended(at);
    group.takes(Some(2), at);
    let first = group.variants[0].session;
    for (folder, is_held) in [
        (Folder::Gone(at), false),
        (Folder::ComesBack(at), true),
        (Folder::NotBack(at), true),
    ] {
        assert!(folder.is_gone());
        group.variants[0].folder = folder;
        assert_eq!(group.holds().any(|held| held == first), is_held);
    }
}

#[test]
fn a_proof_of_an_earlier_turn_is_known_and_let_go() {
    let at = time::now();
    let later = Some(at + TimeDelta::minutes(1));
    let mut proof = VariantProof {
        size: Some(Size::default()),
        checks: VariantChecks::NoneChosen,
        dollars: Some(2.),
        looked_at: Some(at),
        ..VariantProof::default()
    };
    assert!(!proof.is_of_an_earlier_turn(None));
    assert!(!proof.is_of_an_earlier_turn(Some(at)));
    assert!(proof.is_of_an_earlier_turn(later));
    proof.begins_anew();
    assert_eq!((proof.size, proof.looked_at), (None, None));
    assert_eq!(proof.checks, VariantChecks::NotYet);
    assert_eq!(proof.dollars, Some(2.), "what it took is still true");
    assert!(!proof.is_of_an_earlier_turn(later));
}

#[test]
fn nobody_is_taken_while_at_work() {
    let at = time::now();
    let (mut group, _) = made(at);
    assert!(!group.takes(Some(1), at));
    assert!(!group.is_over());
    assert!(group.takes(None, at), "none of them may be taken any time");
    assert_eq!(group.state, GroupState::None);
}

#[test]
fn what_checks_the_work_is_told_by_its_kind() {
    let touched = Touched::by([
        "lib/cart.dart",
        "test/cart_test.dart",
        "src/cart.test.ts",
        "app/src/main/CartTest.kt",
        "tests/test_cart.py",
        "src/contest.rs",
        "src/latest.ts",
        ".ade/config.toml",
        ".github/workflows/check.yml",
        ".gitlab-ci.yml",
        "src/__snapshots__/cart.tsx.snap",
        "test/goldens/cart.png",
    ]);
    let expected = Touched {
        tests: 4,
        rules: 1,
        pipelines: 2,
        likenesses: 2,
    };
    assert_eq!(touched, expected);
    assert!(Touched::by(["src/cart.rs"]).is_nothing());
}

#[test]
fn the_first_words_of_the_agent_end_with_its_first_sentence() {
    for (said, expected) in [
        ("Done. The totals are right now.", "Done."),
        ("\n\n  Version 1.2 is out! Look", "Version 1.2 is out!"),
        (
            "Готово: итог сходится\nи тесты есть",
            "Готово: итог сходится",
        ),
        ("no end", "no end"),
        ("***\n## Done\nThe form works.", "Done"),
    ] {
        assert_eq!(first_words(said).as_deref(), Some(expected));
    }
    assert_eq!(first_words(" \n "), None);
    let long = first_words(&"й".repeat(300)).unwrap();
    assert_eq!(long.chars().count(), 241);
}

#[test]
fn nothing_checked_is_never_told_as_passed() {
    let check = |passed| VariantCheck {
        name: "tests".to_owned(),
        passed,
        how: String::new(),
    };
    for silent in [
        VariantChecks::NotYet,
        VariantChecks::NoneChosen,
        VariantChecks::NoneApproved,
        VariantChecks::Ran(Vec::new()),
        VariantChecks::Ran(vec![check(true), check(false)]),
    ] {
        assert!(!silent.passed(), "{silent:?}");
    }
    assert!(VariantChecks::Ran(vec![check(true)]).passed());
}
