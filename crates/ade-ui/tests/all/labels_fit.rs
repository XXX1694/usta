use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ade_core::{Scene, TextSize};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{ids, text_size};
use ade_words::{Tongue, here};
use gpui_kit::base::test_support::ElementSnapshot;
use gpui_kit::{Context, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::heard::Heard;
use crate::support::tour::{comes_in, controls, opens, told};

const LEAST: (f32, f32) = (880., 678.);
const CUT: char = '…';
const TALL: f32 = 6_000.;
const A_ROUNDING: f32 = 1.;
const AIR_OF_A_TAB: f32 = 10.;
const OF_THE_DEMO: &str = "demo::";
const OF_THE_BAR: &str = "bar-";
const OVER_WHAT_ROLLS: [&str; 2] = [ids::HOME_COMMAND, ids::HOME_COMMAND_SEND];

type Go = fn(&mut Cockpit, &mut Context<Cockpit>);

const PLACES: [(&str, Scene, Go); 14] = [
    ("Home", Scene::Home, |_, _| {}),
    ("the evening", Scene::Queue, |_, _| {}),
    ("the morning", Scene::Morning, |_, _| {}),
    ("a chat", Scene::Chat, |_, _| {}),
    ("a permission", Scene::Permission, |_, _| {}),
    ("a deletion", Scene::PermissionDelete, |_, _| {}),
    ("a plan", Scene::Plan, |_, _| {}),
    ("a question", Scene::Question, |_, _| {}),
    ("Changes", Scene::Road, |view, cx| {
        view.show_panel(PanelTab::Changes, cx);
    }),
    ("Preview", Scene::Preview, |view, cx| {
        view.show_panel(PanelTab::Preview, cx);
    }),
    ("the team", Scene::Team, |view, cx| {
        view.show_panel(PanelTab::Team, cx);
    }),
    ("a request", Scene::PrFailed, |view, cx| {
        view.show_panel(PanelTab::Changes, cx);
    }),
    ("the commits", Scene::Chat, |view, cx| {
        view.show_panel(PanelTab::Commits, cx);
    }),
    ("Settings", Scene::Home, |view, cx| view.show_settings(cx)),
];

fn phrases(tongue: usize) -> BTreeSet<&'static str> {
    let texts = ade_words::ALL.iter();
    let texts = texts.filter(|entry| !entry.name.starts_with(OF_THE_DEMO));
    let texts = texts.flat_map(|entry| entry.said[tongue].iter().copied());
    texts.filter(|text| !text.contains('{')).collect()
}

fn cut_labels(widths: &BTreeMap<String, Pixels>, phrases: &BTreeSet<&str>) -> Vec<String> {
    let cut = widths.keys().filter_map(|line| line.strip_suffix(CUT));
    let cut = cut.filter(|stem| !stem.is_empty() && !phrases.contains(&*format!("{stem}{CUT}")));
    let labels = cut.filter_map(|stem| {
        let goes_on = |line: &&String| line.starts_with(stem) && !line.ends_with(CUT);
        let whole: Vec<&String> = widths.keys().filter(goes_on).collect();
        let is_a_label = |line: &&String| phrases.contains(line.as_str());
        let is_cut = !whole.is_empty() && whole.iter().all(is_a_label);
        is_cut.then(|| format!("{whole:?} is cut to “{stem}{CUT}”"))
    });
    labels.collect()
}

fn squeezed(all: &[ElementSnapshot], widths: &BTreeMap<String, Pixels>) -> Vec<String> {
    let edge = px(LEAST.0 + A_ROUNDING);
    let mut found = Vec::new();
    for control in all {
        let bounds = control.bounds();
        if bounds.right() > edge || bounds.left() < px(-A_ROUNDING) {
            found.push(format!("{} leaves the window: {bounds:?}", told(control)));
        }
        let own = control.label().and_then(|label| widths.get(label));
        if let Some(wide) = own.filter(|wide| **wide > bounds.size.width + px(A_ROUNDING)) {
            let label = control.label().unwrap_or_default();
            let room = bounds.size.width;
            found.push(format!("“{label}” needs {wide:?} and has {room:?}"));
        }
    }
    found
}

fn rolls_under(one: &ElementSnapshot, other: &ElementSnapshot) -> bool {
    let is_in = |found: &ElementSnapshot, id: &'static str| found.path().contains(&id.into());
    let is_over = |found: &ElementSnapshot| {
        told(found).starts_with(OF_THE_BAR) || OVER_WHAT_ROLLS.iter().any(|id| is_in(found, id))
    };
    is_over(one) != is_over(other)
        || is_in(one, ids::SESSION_TIMELINE) != is_in(other, ids::SESSION_TIMELINE)
}

fn overlapping(all: &[ElementSnapshot]) -> Vec<String> {
    let mut found = Vec::new();
    for (at, one) in all.iter().enumerate() {
        for other in &all[at + 1..] {
            let is_inside =
                one.path().starts_with(other.path()) || other.path().starts_with(one.path());
            let (a, b) = (one.bounds(), other.bounds());
            let shared = a.intersect(&b).size;
            let lies_on = shared.width > px(AIR_OF_A_TAB) && shared.height > px(2.);
            let is_a_child = |a: gpui_kit::Bounds<Pixels>, b: gpui_kit::Bounds<Pixels>| {
                a.contains(&b.center())
                    && a.size.width >= b.size.width
                    && a.size.height >= b.size.height
            };
            if lies_on
                && !rolls_under(one, other)
                && !is_inside
                && !is_a_child(a, b)
                && !is_a_child(b, a)
            {
                found.push(format!("{} {a:?} lies on {} {b:?}", told(one), told(other)));
            }
        }
    }
    found
}

fn look(
    (heard, cut): (&Heard, &mut usize),
    tongue: Tongue,
    at: usize,
    cx: &mut VisualTestContext,
) -> Vec<String> {
    let _here = here(tongue);
    let mut found = Vec::new();
    for high in [TALL, LEAST.1] {
        cx.simulate_resize(size(px(LEAST.0 + 20.), px(high)));
        comes_in(cx);
        heard.widths();
        cx.simulate_resize(size(px(LEAST.0), px(high)));
        comes_in(cx);
        let widths = heard.widths();
        *cut += widths.keys().filter(|line| line.ends_with(CUT)).count();
        let all = controls(cx);
        found.extend(cut_labels(&widths, &phrases(at)));
        found.extend(squeezed(&all, &widths));
        found.extend(overlapping(&all));
    }
    found
}

#[test]
fn every_label_is_whole_in_the_smallest_window_in_every_language() {
    let heard = Arc::new(Heard::default());
    let (mut all, mut cut): (Vec<String>, usize) = (Vec::new(), 0);
    for (name, scene, go) in PLACES {
        let mut cx: TestAppContext = heard.context();
        cx.update(|cx| cx.set_reduce_motion(true));
        let (_, cockpit, cx) = opens(scene, &mut cx);
        cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
        cockpit.update(cx, go);
        comes_in(cx);
        for (at, tongue) in Tongue::ALL.into_iter().enumerate() {
            let found = look((&heard, &mut cut), tongue, at, cx);
            all.extend(found.iter().map(|it| format!("{name}, {tongue:?}: {it}")));
        }
    }
    assert!(cut > 20, "titles are cut and the test hears it: {cut}");
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}
