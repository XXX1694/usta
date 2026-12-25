use std::collections::BTreeSet;

use ade_core::Scene;
use gpui_kit::base::test_support::snapshots;
use gpui_kit::{FocusHandle, TestAppContext, VisualTestContext};

use crate::support::keys::press;
use crate::support::tour::{controls, every_dialog, every_place, nameless, opens, told};

const MOST_STOPS: usize = 90;
const MOST_ROWS: usize = 60;
const WALKED: [Scene; 6] = [
    Scene::Home,
    Scene::Chat,
    Scene::Permission,
    Scene::Question,
    Scene::BoardReport,
    Scene::Team,
];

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

fn reached(cx: &mut VisualTestContext) -> BTreeSet<String> {
    let mut stops: Vec<FocusHandle> = Vec::new();
    let mut all = BTreeSet::new();
    for _ in 0..MOST_STOPS {
        press(cx, "tab");
        let (stop, here) = held(cx);
        let is_new = stop.as_ref().is_some_and(|stop| !stops.contains(stop));
        if !is_new && !here.is_empty() && here.is_subset(&all) {
            break;
        }
        stops.extend(stop);
        all.extend(here);
        for _ in 0..MOST_ROWS {
            press(cx, "down");
            let (_, here) = held(cx);
            if here.is_subset(&all) {
                break;
            }
            all.extend(here);
        }
    }
    all
}

fn out_of_reach(cx: &mut VisualTestContext) -> Vec<String> {
    let mut wanted = controls(cx);
    wanted.retain(|it| it.disabled() != Some(true) && it.try_focused().is_ok());
    let wanted: BTreeSet<String> = wanted.iter().map(told).collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let reached = reached(cx);
    wanted.difference(&reached).cloned().collect()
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

#[gpui_kit::test]
fn every_control_is_reached_by_the_keyboard_alone(cx: &mut TestAppContext) {
    let mut all: Vec<String> = Vec::new();
    for scene in WALKED {
        every_place(scene, cx, |place, cx| {
            let found = out_of_reach(cx);
            all.extend(found.iter().map(|it| format!("{scene:?}, {place}: {it}")));
        });
    }
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}
