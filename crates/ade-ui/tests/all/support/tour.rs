use std::collections::BTreeSet;
use std::time::Duration;

use ade_core::{EventBus, Scene, time};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::shortcuts::{NewSession, OpenPalette, ShowAbout};
use ade_ui::{Shell, stage};
use gpui_kit::base::test_support::{ElementSnapshot, snapshots};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Context, ElementId, Entity, Role, TestAppContext, VisualTestContext, px, size};

use super::keys::bind;
use super::{frame, open_on, wait_until};

const COMES_IN: Duration = Duration::from_millis(1_200);
const CONTROLS: [Role; 6] = [
    Role::Button,
    Role::Switch,
    Role::CheckBox,
    Role::RadioButton,
    Role::Tab,
    Role::TextInput,
];

type Go = fn(&mut Cockpit, &mut Context<Cockpit>);

const PLACES: [(&str, Go); 7] = [
    ("where it opens", |_, _| {}),
    ("Changes", |view, cx| view.show_panel(PanelTab::Changes, cx)),
    ("Preview", |view, cx| view.show_panel(PanelTab::Preview, cx)),
    ("Terminal", |view, cx| {
        view.show_panel(PanelTab::Terminal, cx)
    }),
    ("Home", |view, cx| view.show_home(cx)),
    ("the board", |view, cx| view.open_board(cx)),
    ("Settings", |view, cx| view.show_settings(cx)),
];

pub fn opens(
    scene: Scene,
    cx: &mut TestAppContext,
) -> (Entity<Shell>, Entity<Cockpit>, &mut VisualTestContext) {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let cockpit = bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(scene, &shell, toolbox, &bus, cx);
    });
    if scene == Scene::BoardReport {
        wait_until(cx, "the report", |cx| {
            cx.update(|_, cx| {
                let stage = stage::current(cx).expect("a scene is set");
                stage.read(cx).is_ready(cx)
            })
        });
    }
    comes_in(cx);
    (shell, cockpit, cx)
}

pub fn comes_in(cx: &mut VisualTestContext) {
    frame(cx);
    cx.executor().advance_clock(COMES_IN);
    frame(cx);
}

pub fn places(
    scene: Scene,
    count: usize,
    cx: &mut TestAppContext,
    mut look: impl FnMut(&str, &mut VisualTestContext),
) {
    let (_, cockpit, cx) = opens(scene, cx);
    for (name, go) in PLACES.into_iter().take(count) {
        cockpit.update(cx, go);
        comes_in(cx);
        look(name, cx);
    }
}

pub fn every_place(
    scene: Scene,
    cx: &mut TestAppContext,
    look: impl FnMut(&str, &mut VisualTestContext),
) {
    places(scene, PLACES.len(), cx, look);
}

pub fn every_dialog(
    cx: &mut VisualTestContext,
    mut look: impl FnMut(&str, &mut VisualTestContext),
) {
    for name in ["New session", "the palette", "a report"] {
        match name {
            "New session" => cx.dispatch_action(NewSession),
            "the palette" => cx.dispatch_action(OpenPalette),
            _ => cx.dispatch_action(ShowAbout),
        }
        comes_in(cx);
        cx.update(|window, cx| assert!(window.has_active_dialog(cx), "{name} is open"));
        look(name, cx);
        cx.update(|window, cx| window.close_all_dialogs(cx));
        comes_in(cx);
    }
}

pub fn controls(cx: &mut VisualTestContext) -> Vec<ElementSnapshot> {
    let all = cx.update(|window, _| snapshots(window));
    all.into_iter()
        .filter(|it| it.visible() && it.role().is_some_and(|role| CONTROLS.contains(&role)))
        .collect()
}

pub fn kind(id: &ElementId) -> String {
    match id {
        ElementId::NamedChild(parent, _) => kind(parent),
        ElementId::NamedInteger(name, _) | ElementId::Name(name) => name.to_string(),
        other => format!("{other:?}"),
    }
}

pub fn told(found: &ElementSnapshot) -> String {
    let id = found.path().last().map(kind).unwrap_or_default();
    format!("{id} ({:?})", found.role())
}

pub fn nameless(cx: &mut VisualTestContext) -> BTreeSet<String> {
    let mut all = controls(cx);
    all.retain(|found| {
        let is_blank = |said: Option<&str>| said.is_none_or(|said| said.trim().is_empty());
        is_blank(found.label()) && is_blank(found.placeholder())
    });
    all.iter().map(told).collect()
}
