#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_devices::ios::parse_ui;
use ade_devices::{Bounds, DeviceError, Node};

const SCREEN: &str = include_str!("fixtures/describe_ui.json");
const SCREEN_OUTLINE: &str = r#"- screen
  - application "Shop" [e1]
    - image "Shop logo" [e3]
    - text "Welcome back" [e4]
    - textbox "Email" value="pat@example.com" [e5]
    - textbox "Password" [e6]
    - switch "Remember me" value="1" [e8]
    - button "Sign in" [e9]
    - button "Continue with SSO" (disabled) [e10]
    - activityindicator "Loading" [e11]
"#;

fn screen() -> Node {
    parse_ui(SCREEN).unwrap()
}

fn element<'a>(tree: &'a Node, reference: &str) -> &'a Node {
    tree.find(reference)
        .unwrap_or_else(|| panic!("no element {reference}"))
}

fn single(json: &str) -> Node {
    parse_ui(json).unwrap().children.remove(0)
}

#[test]
fn every_element_gets_a_reference_in_reading_order() {
    let tree = screen();

    assert_eq!(tree.role, "screen");
    assert!(tree.reference.is_empty());
    assert_eq!(tree.count(), 12);
    assert_eq!(tree.children.len(), 1);
    assert_eq!(tree.children[0].reference, "e1");
    assert_eq!(tree.children[0].children[0].reference, "e2");
    assert_eq!(element(&tree, "e7").children[0].reference, "e8");
    assert_eq!(element(&tree, "e2").children.len(), 8);
}

#[test]
fn types_and_roles_become_roles() {
    let tree = screen();
    let roles = [
        ("e1", "application"),
        ("e2", "group"),
        ("e3", "image"),
        ("e4", "text"),
        ("e5", "textbox"),
        ("e6", "textbox"),
        ("e7", "group"),
        ("e8", "switch"),
        ("e9", "button"),
        ("e11", "activityindicator"),
    ];
    for (reference, role) in roles {
        assert_eq!(element(&tree, reference).role, role, "{reference}");
    }
}

#[test]
fn names_values_and_states_come_from_the_usual_keys() {
    let tree = screen();

    assert_eq!(element(&tree, "e1").name, "Shop");
    assert_eq!(element(&tree, "e3").name, "Shop logo");
    assert_eq!(element(&tree, "e5").value, "pat@example.com");
    assert_eq!(element(&tree, "e6").value, "");
    assert_eq!(element(&tree, "e8").name, "Remember me");
    assert_eq!(element(&tree, "e8").value, "1");
    assert!(element(&tree, "e9").states.is_empty());
    assert_eq!(element(&tree, "e10").states, ["disabled"]);
}

#[test]
fn frames_become_rounded_bounds() {
    let tree = screen();

    assert_eq!(
        element(&tree, "e9").bounds,
        Some(Bounds {
            x: 16,
            y: 120,
            width: 343,
            height: 44
        })
    );
    assert_eq!(
        element(&tree, "e4").bounds,
        Some(Bounds {
            x: 16,
            y: 220,
            width: 361,
            height: 41
        })
    );
    assert_eq!(element(&tree, "e3").bounds.unwrap().x, 137);
    assert_eq!(element(&tree, "e11").bounds, None);
}

#[test]
fn the_compacted_screen_reads_as_an_outline() {
    assert_eq!(screen().compact().outline(), SCREEN_OUTLINE);
}

#[test]
fn a_single_element_is_read_like_a_list_of_one() {
    let json = r#"{"type":"Button","role":"AXButton","AXLabel":"Sign in","AXValue":null,"title":null,"enabled":true,"frame":{"x":16,"y":120,"width":343,"height":44},"AXUniqueId":"signin","children":[]}"#;

    let alone = parse_ui(json).unwrap();
    let listed = parse_ui(&format!("[{json}]")).unwrap();

    assert_eq!(alone, listed);
    assert_eq!(
        alone.compact().outline(),
        "- screen\n  - button \"Sign in\" [e1]\n"
    );
}

#[test]
fn the_role_falls_back_to_the_ax_role() {
    assert_eq!(single(r#"{"role":"AXStaticText"}"#).role, "text");
    let secret = single(r#"{"role":"AXSecureTextField"}"#);
    assert_eq!(secret.role, "textbox");
    assert!(secret.secret && !secret.outline().contains("secret"));
    assert_eq!(single(r#"{"type":null,"role":"AXLink"}"#).role, "link");
    assert_eq!(single(r#"{"type":"","role":"Heading"}"#).role, "heading");
    assert_eq!(
        single(r#"{"type":"Other","role":"AXButton"}"#).role,
        "group"
    );
    assert_eq!(single(r#"{}"#).role, "group");
}

#[test]
fn odd_elements_are_tolerated() {
    let json = r#"[
        "stray text",
        {"type":"Slider","AXLabel":"","label":"Volume","AXValue":0.5,"enabled":"no","frame":{"x":"left","y":0,"width":10,"height":10},"children":"none"},
        {"type":"Cell","title":"Row","value":true,"frame":null,"children":[null, 7, {"type":"StaticText","AXLabel":"Row"}]}
    ]"#;

    let tree = parse_ui(json).unwrap();

    assert_eq!(tree.children.len(), 2);
    let slider = &tree.children[0];
    assert_eq!(
        (slider.reference.as_str(), slider.role.as_str()),
        ("e1", "slider")
    );
    assert_eq!(
        (slider.name.as_str(), slider.value.as_str()),
        ("Volume", "0.5")
    );
    assert!(slider.states.is_empty());
    assert_eq!(slider.bounds, None);
    let cell = &tree.children[1];
    assert_eq!((cell.name.as_str(), cell.value.as_str()), ("Row", "true"));
    assert_eq!(cell.children.len(), 1);
    assert_eq!(cell.children[0].reference, "e3");
}

#[test]
fn an_empty_list_is_an_empty_screen() {
    assert_eq!(parse_ui("[]").unwrap(), Node::new("screen"));
}

#[test]
fn what_is_not_a_tree_is_a_parse_error() {
    for json in ["", "not json", "42", "\"text\"", "null", "[{\"type\":"] {
        let error = parse_ui(json).unwrap_err();
        assert!(matches!(&error, DeviceError::Parse(_)), "{json}: {error:?}");
    }
}
