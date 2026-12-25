use ade_core::Scene;
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::TestAppContext;

use super::stage::{NARROW, Set, WIDE, set};

fn chat(set: &mut Set<'_>) -> String {
    let lead = set.key(0);
    set.label(ids::crew(lead))
}

fn in_the_headline(told: &str) -> usize {
    let mut parts = told.split(", ");
    let at_work = parts.find_map(|part| part.strip_suffix(" at work"));
    let count = at_work.filter(|count| *count != "Main agent");
    count.map_or(0, |count| count.parse().unwrap())
}

fn counts_are_one(set: &mut Set<'_>, step: usize) {
    let tab = set.at_work();
    let headline = set.label(ids::TEAM_FIGURES);
    let chat = chat(set);
    assert_eq!(in_the_headline(&headline), tab, "step {step}: {headline}");
    assert_eq!(chat.matches(" at work").count(), tab, "step {step}: {chat}");
}

#[gpui_kit::test]
fn the_tab_the_headline_and_the_chat_count_the_same_agents(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let steps = set.cues_left();
    assert!(steps >= 11, "{steps}");
    counts_are_one(&mut set, 0);
    for step in 1..=steps {
        set.cue(1);
        set.rest();
        counts_are_one(&mut set, step);
    }
}

#[gpui_kit::test]
fn the_chat_names_who_is_at_work(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let lead = set.key(0);
    let seen = set.label(ids::crew_told(lead));
    assert_eq!(seen, "Builder 2, Builder 3, Tester at work, 1 done");
    assert_eq!(
        set.label(ids::SESSION_THINKING),
        "Claude is waiting for agents"
    );
}

#[gpui_kit::test]
fn a_narrow_chat_counts_instead_of_cutting_the_names(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, NARROW, cx);
    let lead = set.key(0);
    let seen = set.label(ids::crew_told(lead));
    assert_eq!(seen, "6 agents at work Builder 9 failed");
    counts_are_one(&mut set, 0);
}

#[gpui_kit::test]
fn the_team_is_named_in_the_language_that_is_spoken(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let mut set = set(Scene::Team, WIDE, cx);
    let chat = chat(&mut set);
    assert!(
        chat.starts_with("Сборщик 1 закончил, Сборщик 2 работает"),
        "{chat}"
    );
    let headline = set.label(ids::TEAM_FIGURES);
    assert_eq!(headline, "3 работают, 1 закончил");
}
