use std::collections::BTreeSet;

use ade_core::Scene;
use gpui_kit::base::test_support::snapshots;
use gpui_kit::{FocusHandle, TestAppContext, VisualTestContext};

use crate::support::keys::press;
use crate::support::tour::{controls, every_dialog, every_place, nameless, opens, places, told};

const MOST_STOPS: usize = 90;
const MOST_ROWS: usize = 60;
const AT_ONCE: usize = 6;
const WHERE_IT_OPENS: usize = 1;
const IN_EVERY_PLACE: [Scene; 6] = [
    Scene::Home,
    Scene::Chat,
    Scene::Permission,
    Scene::Question,
    Scene::BoardReport,
    Scene::Team,
];

#[derive(Default)]
struct Reached {
    kinds: BTreeSet<String>,
    unnamed_stops: usize,
}

fn held(cx: &mut VisualTestContext) -> (Option<FocusHandle>, BTreeSet<String>) {
    cx.update(|window, cx| {
        let here = snapshots(window)
            .into_iter()
            .filter(|found| matches!(found.try_focused(), Ok(Some(true))))
            .map(|found| told(&found))
            .collect();
        (window.focused(cx), here)
    })
}

fn reached(cx: &mut VisualTestContext) -> Reached {
    let mut stops: Vec<FocusHandle> = Vec::new();
    let mut all = Reached::default();
    for _ in 0..MOST_STOPS {
        press(cx, "tab");
        let (stop, here) = held(cx);
        let Some(stop) = stop else {
            continue;
        };
        if stops.contains(&stop) {
            break;
        }
        stops.push(stop);
        if here.is_empty() {
            all.unnamed_stops += 1;
        }
        all.kinds.extend(here);
        for _ in 0..MOST_ROWS {
            press(cx, "down");
            let (_, here) = held(cx);
            if here.is_subset(&all.kinds) {
                break;
            }
            all.kinds.extend(here);
        }
    }
    all
}

fn out_of_reach(cx: &mut VisualTestContext) -> Vec<String> {
    let mut wanted = controls(cx);
    wanted.retain(|it| it.disabled() != Some(true));
    let (seen, blind): (Vec<_>, Vec<_>) =
        wanted.into_iter().partition(|it| it.try_focused().is_ok());
    let wanted: BTreeSet<String> = seen.iter().map(told).collect();
    let reached = reached(cx);
    let mut missed: Vec<String> = wanted.difference(&reached.kinds).cloned().collect();
    if reached.unnamed_stops < blind.len() {
        let kinds: BTreeSet<String> = blind.iter().map(told).collect();
        missed.push(format!(
            "{} stops for {} of {kinds:?}",
            reached.unnamed_stops,
            blind.len()
        ));
    }
    missed
}

fn walks(part: usize, cx: &mut TestAppContext) {
    let mut all: Vec<String> = Vec::new();
    for scene in Scene::ALL.into_iter().skip(part * AT_ONCE).take(AT_ONCE) {
        let count = match IN_EVERY_PLACE.contains(&scene) {
            true => usize::MAX,
            false => WHERE_IT_OPENS,
        };
        places(scene, count, cx, |place, cx| {
            let found = out_of_reach(cx);
            all.extend(found.iter().map(|it| format!("{scene:?}, {place}: {it}")));
        });
    }
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}

#[gpui_kit::test]
fn no_control_of_any_scene_is_without_a_name(cx: &mut TestAppContext) {
    let mut all: Vec<String> = Vec::new();
    for scene in Scene::ALL {
        every_place(scene, cx, |place, cx| {
            let found = nameless(cx);
            all.extend(found.iter().map(|it| format!("{scene:?}, {place}: {it}")));
        });
    }
    let (_, _, cx) = opens(Scene::Chat, cx);
    every_dialog(cx, |place, cx| {
        all.extend(nameless(cx).iter().map(|it| format!("{place}: {it}")));
    });
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}

#[test]
fn the_four_walks_cover_every_scene() {
    assert!(Scene::ALL.len() <= AT_ONCE * 4);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_first_scenes(cx: &mut TestAppContext) {
    walks(0, cx);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_second_scenes(cx: &mut TestAppContext) {
    walks(1, cx);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_third_scenes(cx: &mut TestAppContext) {
    walks(2, cx);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_last_scenes(cx: &mut TestAppContext) {
    walks(3, cx);
}
