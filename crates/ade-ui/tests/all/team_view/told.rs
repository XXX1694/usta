use super::stage::{NARROW, Set, WIDE, set};
use ade_core::Scene;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px};

fn play_to_the_end(set: &mut Set<'_>) {
    let left = set.cues_left();
    set.cue(left);
    set.rest();
}

#[gpui_kit::test]
fn the_last_words_of_the_main_agent_are_the_result(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    play_to_the_end(&mut set);
    let told = set.label(ids::TEAM_FOUND);
    assert!(told.starts_with("Receipts are in"), "{told}");
    let main = set.label(ids::team_member(None));
    assert!(!main.is_empty());

    let long = "All eight tests pass.\n\nOne thing does not match the README. ".to_owned()
        + &"The odd cent goes to the largest rest and not to the first share. ".repeat(12)
        + "\n\n```\nlast\n```";
    set.main_ends_with(&long);
    let told = set.label(ids::TEAM_FOUND);
    assert!(
        told.starts_with("All eight tests pass. One thing does not match the README."),
        "{told}"
    );
    let height = set
        .cx
        .update(|window, _| window.find(ids::TEAM_FOUND).bounds().size.height);
    assert!(height > px(110.) && height < px(180.), "{height:?}");
    let last = set.key(3);
    assert!(set.sees(ids::team_member(Some(last))));
}

#[gpui_kit::test]
fn what_the_check_found_stands_in_for_a_silent_main_agent(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamLong, WIDE, cx);
    play_to_the_end(&mut set);
    assert!(set.sees_words("What the check found"));
}

#[gpui_kit::test]
fn the_main_agent_is_never_counted(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert_eq!(set.at_work(), 3, "the main agent waits");
    set.main_runs("cargo test");
    assert_eq!(set.at_work(), 3, "it has a name of its own: Claude");
}

#[gpui_kit::test]
fn a_second_job_is_still_told_when_all_is_done(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    play_to_the_end(&mut set);
    let (once, twice) = (set.key(0), set.key(2));
    set.told_time(0);
    assert!(!set.sees(ids::team_runs(Some(once))));
    set.told_time(2);
    assert_eq!(set.label(ids::team_runs(Some(twice))), "2 runs");
}
