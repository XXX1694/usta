#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::ios::Simctl;
use ade_devices::{Device, Node};
use serde_json::{Value, json};
use support::{Stage, fails, says};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";

fn element(role: &str, name: &str, at: [i32; 4]) -> Value {
    json!({
        "role": role,
        "type": role.trim_start_matches("AX"),
        "AXLabel": name,
        "enabled": name != "Pay",
        "frame": { "x": at[0], "y": at[1], "width": at[2], "height": at[3] },
        "children": [],
    })
}

fn safari() -> Value {
    let mut view = element("AXGroup", "", [0, 0, 402, 874]);
    view["AXUniqueId"] = json!("WebView");
    let bar = element("AXButton", "Back", [34, 792, 48, 48]);
    let mut app = element("AXApplication", "Safari", [0, 0, 402, 874]);
    app["children"] = json!([view, bar]);
    json!([app])
}

fn answers(elements: &[Value]) -> String {
    let ready = json!({ "ready": true }).to_string();
    let told = elements.iter().map(|element| {
        json!({ "command": "describe-ui", "data": { "result": element } }).to_string()
    });
    std::iter::once(ready)
        .chain(told)
        .collect::<Vec<_>>()
        .join("\n")
}

fn named(tree: &Node) -> Vec<(String, String, bool)> {
    let mut all = vec![(
        tree.role.clone(),
        tree.name.clone(),
        tree.states.iter().any(|state| state == "disabled"),
    )];
    all.extend(tree.children.iter().flat_map(named));
    all.retain(|(_, name, _)| !name.is_empty());
    all
}

fn tree_with(serve: support::Turn) -> (Node, String) {
    let stage = Stage::open();
    let xcrun = stage
        .fake("xcrun")
        .on("simctl list devices --json", says(SIMULATORS))
        .build();
    let axe = stage
        .fake("axe")
        .on(
            &format!("describe-ui --udid {UDID}"),
            says(&safari().to_string()),
        )
        .hearing(&format!("serve --udid {UDID}"), serve)
        .build();
    let simctl = xcrun.program().with(&["simctl"]);
    let mut device = Simctl::with(simctl, Some(axe.program()))
        .attach(UDID)
        .unwrap();
    (device.tree().unwrap(), axe.heard())
}

#[test]
fn a_page_in_safari_is_read_by_asking_what_lies_at_its_points() {
    let field = element("AXTextField", "Passenger", [24, 199, 245, 49]);
    let shown = answers(&[
        element("AXButton", "Pay", [24, 369, 59, 49]),
        element("AXGroup", "", [0, 0, 402, 874]),
        element("AXHeading", "Ferry tickets", [24, 90, 204, 43]),
        field.clone(),
        field,
        element("AXButton", "Back", [34, 792, 48, 48]),
    ]);
    let (tree, asked) = tree_with(says(&shown));
    let is = |role: &str, name: &str, off: bool| (role.to_owned(), name.to_owned(), off);
    assert_eq!(
        named(&tree)[1..],
        [
            is("heading", "Ferry tickets", false),
            is("textbox", "Passenger", false),
            is("button", "Pay", true),
            is("button", "Back", false),
        ]
    );
    assert!(asked.contains("describe-ui --point 60,6\n"), "{asked}");
    assert!(asked.contains("describe-ui --point 341,6\n"), "{asked}");
    let again = "describe-ui --point 201,102\n";
    assert!(!asked.contains(again), "a known element is asked for again");
}

#[test]
fn a_page_that_cannot_be_read_leaves_the_rest_of_the_screen() {
    let (tree, _) = tree_with(fails("Error: Unknown option 'serve'"));
    let names: Vec<String> = named(&tree).into_iter().map(|(_, name, _)| name).collect();
    assert_eq!(names, ["Safari", "WebView", "Back"]);
}
