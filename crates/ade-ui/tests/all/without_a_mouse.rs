use std::collections::BTreeSet;

use ade_core::Scene;
use ade_ui::ids;
use gpui_kit::base::test_support::snapshots;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{FocusHandle, Modifiers, Role, TestAppContext, VisualTestContext, point, px};

use crate::support::frame;
use crate::support::keys::press;
use crate::support::tour::{
    comes_in, controls, every_dialog, every_place, nameless, opens, places, told,
};

const MOST_STOPS: usize = 150;
const MOST_ROWS: usize = 60;
const MOST_IN_A_ROW: usize = 4;
const WALKS: usize = 8;
const AT_ONCE: usize = Scene::ALL.len().div_ceil(WALKS);
const WHERE_IT_OPENS: usize = 1;
const A_DASH_AND_AN_ID: usize = 37;
const A_LANE_AT_WORK: &str = "board-lane";
const HELD_BY_A_LIST: [(&str, &str); 7] = [
    ("timeline-row", ids::FEED_KEYS),
    ("crew", ids::FEED_KEYS),
    ("subagent", ids::FEED_KEYS),
    ("changes-index-file", ids::DIFF_KEYS),
    ("home-answer", "session-menu"),
    ("queue-over-way", "queue-over"),
    ("routine-turns", "routine"),
];
const IN_EVERY_PLACE: [Scene; 6] = [
    Scene::Home,
    Scene::Chat,
    Scene::Permission,
    Scene::Question,
    Scene::BoardReport,
    Scene::Team,
];

#[derive(Default)]
struct Held {
    stop: Option<FocusHandle>,
    places: BTreeSet<String>,
    kinds: BTreeSet<String>,
    is_a_tab: bool,
}

fn held(cx: &mut VisualTestContext) -> Held {
    cx.update(|window, cx| {
        let mut here = Held {
            stop: window.focused(cx),
            ..Held::default()
        };
        for found in snapshots(window) {
            if matches!(found.try_focused(), Ok(Some(true))) {
                here.is_a_tab |= found.role() == Some(Role::Tab);
                here.places.insert(format!("{:?}", found.path()));
                here.kinds.insert(told(&found));
            }
        }
        here
    })
}

fn stands_on(stop: &FocusHandle, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus(stop, cx));
    frame(cx);
}

#[derive(Default)]
struct Reached {
    stops: Vec<FocusHandle>,
    unseen: Vec<FocusHandle>,
    times_lost: usize,
    kinds: BTreeSet<String>,
    unnamed_stops: usize,
}

impl Reached {
    fn looks(&mut self, cx: &mut VisualTestContext) -> Held {
        let here = held(cx);
        self.kinds.extend(here.kinds.iter().cloned());
        here
    }

    fn goes_round(&mut self, key: &str, cx: &mut VisualTestContext) {
        let mut was_lost = false;
        for _ in 0..MOST_STOPS {
            press(cx, key);
            let here = self.looks(cx);
            let Some(stop) = here.stop else {
                was_lost = true;
                continue;
            };
            let is_seen = !here.places.is_empty();
            if self.stops.contains(&stop) {
                let is_there = is_seen || self.unseen.contains(&stop);
                if is_there && !was_lost {
                    return;
                }
                self.times_lost += usize::from(!is_there);
                was_lost = true;
                continue;
            }
            was_lost = !is_seen;
            if !is_seen {
                self.unseen.push(stop.clone());
                self.unnamed_stops += 1;
            }
            self.stops.push(stop);
        }
    }

    fn walks_along(&mut self, key: &str, cx: &mut VisualTestContext) {
        let mut been = BTreeSet::from([self.looks(cx).places]);
        for _ in 0..MOST_ROWS {
            press(cx, key);
            let here = self.looks(cx);
            if !been.insert(here.places) {
                return;
            }
            if let Some(row) = here.stop {
                self.looks_inside(&row, cx);
            }
        }
    }

    fn looks_inside(&mut self, row: &FocusHandle, cx: &mut VisualTestContext) {
        for _ in 0..MOST_IN_A_ROW {
            press(cx, "tab");
            let here = self.looks(cx);
            if here.stop.is_none_or(|stop| self.stops.contains(&stop)) {
                break;
            }
        }
        stands_on(row, cx);
    }
}

fn reached(cx: &mut VisualTestContext) -> Reached {
    let mut all = Reached::default();
    let begins = held(cx).stop;
    all.goes_round("tab", cx);
    if let Some(begins) = begins {
        stands_on(&begins, cx);
    }
    all.goes_round("shift-tab", cx);
    for stop in all.stops.clone() {
        stands_on(&stop, cx);
        if held(cx).is_a_tab {
            all.walks_along("right", cx);
            continue;
        }
        all.walks_along("down", cx);
        all.walks_along("up", cx);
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
    let left: BTreeSet<String> = controls(cx).iter().map(told).collect();
    let has_ended = |missed: &str| missed.starts_with(A_LANE_AT_WORK) && !left.contains(missed);
    let is_held = |missed: &str| {
        let own = |kind: &str, name: &str| {
            let kind = kind.split(' ').next().unwrap_or_default();
            let rest = kind.strip_prefix(name);
            rest.is_some_and(|rest| rest.is_empty() || rest.len() == A_DASH_AND_AN_ID)
        };
        let lists = HELD_BY_A_LIST.iter().filter(|(row, _)| own(missed, row));
        let mut lists = lists.map(|(_, list)| list);
        lists.any(|list| reached.kinds.iter().any(|kind| own(kind, list)))
    };
    let missed = wanted.difference(&reached.kinds).cloned();
    let missed = missed.filter(|it| !is_held(it) && !has_ended(it));
    let mut missed: Vec<String> = missed.collect();
    if reached.unnamed_stops < blind.len() {
        let kinds: BTreeSet<String> = blind.iter().map(told).collect();
        missed.push(format!(
            "{} stops for {} of {kinds:?}",
            reached.unnamed_stops,
            blind.len()
        ));
    }
    if !missed.is_empty() {
        let (stops, lost) = (reached.stops.len(), reached.times_lost);
        missed.push(format!("after {stops} stops, {lost} of them went away"));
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
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut all: Vec<String> = Vec::new();
    for scene in Scene::ALL {
        if matches!(scene, Scene::Board | Scene::BoardReport | Scene::Phones) {
            continue;
        }
        every_place(scene, cx, |place, cx| {
            let found = nameless(cx);
            all.extend(found.iter().map(|it| format!("{scene:?}, {place}: {it}")));
        });
    }
    let (_, _, cx) = opens(Scene::Chat, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    every_dialog(cx, |place, cx| {
        all.extend(nameless(cx).iter().map(|it| format!("{place}: {it}")));
    });
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}

#[test]
fn the_walks_cover_every_scene() {
    assert!(Scene::ALL.len() <= AT_ONCE * WALKS);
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
fn the_keyboard_alone_reaches_every_control_of_the_fourth_scenes(cx: &mut TestAppContext) {
    walks(3, cx);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_fifth_scenes(cx: &mut TestAppContext) {
    walks(4, cx);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_sixth_scenes(cx: &mut TestAppContext) {
    walks(5, cx);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_seventh_scenes(cx: &mut TestAppContext) {
    walks(6, cx);
}

#[gpui_kit::test]
fn the_keyboard_alone_reaches_every_control_of_the_last_scenes(cx: &mut TestAppContext) {
    walks(7, cx);
}

#[gpui_kit::test]
fn the_keyboard_never_stays_on_what_is_gone(cx: &mut TestAppContext) {
    let (_, cockpit, cx) = opens(Scene::Chat, cx);
    cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    frame(cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    comes_in(cx);
    press(cx, "tab");
    let first = held(cx);
    assert!(
        !first.places.is_empty(),
        "Tab begins with the page that came"
    );
    press(cx, "tab");
    assert_ne!(held(cx).places, first.places, "and goes on");
}

#[gpui_kit::test]
fn a_click_beside_the_words_leaves_the_keyboard_in_the_message_box(cx: &mut TestAppContext) {
    let (_, _, cx) = opens(Scene::Chat, cx);
    cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    frame(cx);
    let before = held(cx).places;
    cx.simulate_click(point(px(24.), px(400.)), Modifiers::none());
    frame(cx);
    assert_eq!(held(cx).places, before);
}
