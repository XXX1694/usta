use std::collections::BTreeSet;

use ade_core::Scene;
use ade_ui::cockpit::{Cockpit, PanelTab};
use gpui_kit::{Context, TestAppContext, VisualTestContext, px, size};
use serde_json::{Map, Value, json};

use crate::support::frame;
use crate::support::tour::{comes_in, every_dialog, opens};

const PRESSED: [&str; 12] = [
    "Button",
    "DefaultButton",
    "Link",
    "CheckBox",
    "Switch",
    "RadioButton",
    "Tab",
    "MenuItem",
    "MenuItemCheckBox",
    "MenuItemRadio",
    "ListBoxOption",
    "TreeItem",
];
const FILLED_IN: [&str; 10] = [
    "TextInput",
    "MultilineTextInput",
    "SearchInput",
    "PasswordInput",
    "NumberInput",
    "ComboBox",
    "EditableComboBox",
    "Slider",
    "SpinButton",
    "Terminal",
];
const CLICKED: &str = "Click";
const TALL: f32 = 6_000.;

type Go = fn(&mut Cockpit, &mut Context<Cockpit>);

const PLACES: [(&str, Scene, Go); 9] = [
    ("Home", Scene::Home, |_, _| {}),
    ("the evening on Home", Scene::Queue, |_, _| {}),
    ("a chat", Scene::Chat, |_, _| {}),
    ("a permission", Scene::Permission, |_, _| {}),
    ("a question", Scene::Question, |_, _| {}),
    ("Changes", Scene::Road, |view, cx| {
        view.show_panel(PanelTab::Changes, cx);
    }),
    ("Changes of a request", Scene::PrForm, |view, cx| {
        view.show_panel(PanelTab::Changes, cx);
    }),
    ("Settings", Scene::Home, |view, cx| view.show_settings(cx)),
    ("Preview", Scene::Preview, |view, cx| {
        view.show_panel(PanelTab::Preview, cx);
    }),
];

struct Tree(Map<String, Value>);

fn heard(cx: &mut VisualTestContext) -> Tree {
    frame(cx);
    let told = cx.update(|window, _| window.debug_a11y_tree_json());
    let mut told: Value = serde_json::from_str(&told.expect("a screen reader is there")).unwrap();
    match told["nodes"].take() {
        Value::Object(nodes) => Tree(nodes),
        other => panic!("no tree: {other}"),
    }
}

impl Tree {
    fn says(node: &Value, what: &str) -> Option<String> {
        let said = node["aria"][what].as_str()?.trim();
        (!said.is_empty()).then(|| said.to_owned())
    }

    fn words_inside(&self, node: &Value) -> bool {
        let children = node["children"].as_array().into_iter().flatten();
        let mut children = children.filter_map(|id| self.0.get(id.as_str()?));
        children.any(|child| {
            let is_label = child["aria"]["role"] == "Label";
            is_label && Self::says(child, "value").is_some()
                || Self::says(child, "label").is_some()
                || self.words_inside(child)
        })
    }

    fn nameless(&self) -> BTreeSet<String> {
        let nodes = self.0.values().filter(|node| {
            let role = node["aria"]["role"].as_str().unwrap_or_default();
            let acts = node["aria"]["on_action"].as_array();
            let is_clicked = acts.is_some_and(|acts| acts.iter().any(|act| act == CLICKED));
            if Self::says(node, "label").is_some() {
                return false;
            }
            match FILLED_IN.contains(&role) {
                true => true,
                false => (PRESSED.contains(&role) || is_clicked) && !self.words_inside(node),
            }
        });
        let told = nodes.map(|node| {
            let of = |what: &str| node[what].as_str().unwrap_or("?").to_owned();
            let role = node["aria"]["role"].as_str().unwrap_or("?");
            let (id, view, place) = (of("element_id"), of("view"), of("source_location"));
            format!("{role} {id} of {view}, {place}")
        });
        told.collect()
    }

    fn count(&self, roles: &[&str]) -> usize {
        let role = |node: &Value| node["aria"]["role"].as_str().map(str::to_owned);
        let all = self.0.values().filter_map(role);
        all.filter(|role| roles.contains(&role.as_str())).count()
    }
}

fn node(role: &str, more: &Value, children: &[&str]) -> Value {
    let mut node = json!({ "aria": { "role": role }, "children": children, "element_id": "it" });
    for (key, value) in more.as_object().into_iter().flatten() {
        node["aria"][key] = value.clone();
    }
    node
}

#[test]
fn a_button_or_a_field_without_a_name_is_found() {
    let blank = json!({ "label": " " });
    let tree = |nodes: Value| match nodes {
        Value::Object(nodes) => Tree(nodes).nameless().len(),
        _ => 0,
    };
    let word = node("Label", &json!({ "value": "Commit" }), &[]);
    let named = json!({ "a": node("Button", &json!({}), &["b"]), "b": word });
    assert_eq!(tree(named), 0, "its words are its name");
    assert_eq!(tree(json!({ "a": node("Button", &blank, &[]) })), 1);
    assert_eq!(
        tree(json!({ "a": node("Group", &json!({ "on_action": ["Click"] }), &[]) })),
        1
    );
    let hint = json!({ "placeholder": "Search" });
    assert_eq!(
        tree(json!({ "a": node("TextInput", &hint, &[]) })),
        1,
        "a hint is no name"
    );
    let field = json!({ "label": "Search" });
    assert_eq!(tree(json!({ "a": node("TextInput", &field, &[]) })), 0);
}

#[gpui_kit::test]
fn a_screen_reader_hears_the_name_of_every_button_and_field(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (mut mute, mut fields): (Vec<String>, usize) = (Vec::new(), 0);
    for (name, scene, go) in PLACES {
        let (_, cockpit, cx) = opens(scene, cx);
        cx.simulate_accessibility_activation();
        cockpit.update(cx, go);
        comes_in(cx);
        let tree = heard(cx);
        assert!(tree.count(&PRESSED) > 5, "{name}: hardly a button is told");
        fields += tree.count(&FILLED_IN);
        mute.extend(tree.nameless().iter().map(|it| format!("{name}: {it}")));
        cx.simulate_resize(size(px(1440.), px(TALL)));
        comes_in(cx);
        let tree = heard(cx);
        mute.extend(
            tree.nameless()
                .iter()
                .map(|it| format!("{name}, tall: {it}")),
        );
    }
    assert!(fields > 5, "the fields are told: {fields}");
    assert!(mute.is_empty(), "\n{}", mute.join("\n"));
}

#[gpui_kit::test]
fn a_screen_reader_hears_the_names_in_every_dialog(cx: &mut TestAppContext) {
    let (_, _, cx) = opens(Scene::Chat, cx);
    cx.simulate_accessibility_activation();
    let mut mute: Vec<String> = Vec::new();
    every_dialog(cx, |name, cx| {
        let tree = heard(cx);
        mute.extend(tree.nameless().iter().map(|it| format!("{name}: {it}")));
    });
    assert!(mute.is_empty(), "\n{}", mute.join("\n"));
}
