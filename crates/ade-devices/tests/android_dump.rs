#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_devices::android::parse_dump;
use ade_devices::{Bounds, DeviceError, Node};

const LOGIN: &str = include_str!("fixtures/login_dump.xml");
const LOGIN_OUTLINE: &str = r#"- screen
  - image "Shop logo" [e5]
  - text "Welcome back" [e6]
  - textbox "Email" value="pat@example.com" (focused) [e7]
  - textbox "Password" value="••••••" (password) [e8]
  - button "Show password" [e9]
  - checkbox "Remember me" (checked) [e11]
  - text "Forgot password?" [e12]
  - button "Sign in" [e13]
  - button "Continue with SSO" (disabled) [e14]
  - button [e15]
    - text "Create account" [e16]
  - switch "Use biometrics" [e17]
  - radiogroup [e18]
    - radio "Personal" (checked) [e19]
    - radio "Business" [e20]
  - text "English" (selected) [e21]
  - progressbar [e22]
"#;

fn login() -> Node {
    parse_dump(LOGIN).unwrap()
}

fn element<'a>(tree: &'a Node, reference: &str) -> &'a Node {
    tree.find(reference)
        .unwrap_or_else(|| panic!("no element {reference}"))
}

fn single(attributes: &str) -> Node {
    let xml = format!("<hierarchy rotation=\"0\"><node {attributes} /></hierarchy>");
    parse_dump(&xml).unwrap().children.remove(0)
}

fn preorder(node: &Node, references: &mut Vec<String>) {
    if !node.reference.is_empty() {
        references.push(node.reference.clone());
    }
    for child in &node.children {
        preorder(child, references);
    }
}

#[test]
fn every_node_gets_a_reference_in_reading_order() {
    let tree = login();
    let mut references = Vec::new();
    preorder(&tree, &mut references);

    let expected: Vec<String> = (1..=22).map(|number| format!("e{number}")).collect();
    assert_eq!(references, expected);
    assert_eq!(tree.role, "screen");
    assert!(tree.reference.is_empty());
    assert_eq!(tree.count(), 23);
}

#[test]
fn classes_become_roles() {
    let tree = login();
    let roles = [
        ("e1", "view"),
        ("e2", "view"),
        ("e4", "view"),
        ("e5", "image"),
        ("e6", "text"),
        ("e7", "textbox"),
        ("e9", "button"),
        ("e11", "checkbox"),
        ("e13", "button"),
        ("e15", "button"),
        ("e17", "switch"),
        ("e18", "radiogroup"),
        ("e19", "radio"),
        ("e22", "progressbar"),
    ];
    for (reference, role) in roles {
        assert_eq!(element(&tree, reference).role, role, "{reference}");
    }
}

#[test]
fn names_values_and_states_come_from_the_attributes() {
    let tree = login();

    let email = element(&tree, "e7");
    assert_eq!(email.name, "Email");
    assert_eq!(email.value, "pat@example.com");
    assert_eq!(email.states, ["focused"]);

    let password = element(&tree, "e8");
    assert_eq!(password.name, "Password");
    assert_eq!(password.value, "••••••");
    assert_eq!(password.states, ["password"]);
    assert!(password.secret && !element(&tree, "e9").secret);

    assert_eq!(element(&tree, "e5").name, "Shop logo");
    assert_eq!(element(&tree, "e9").name, "Show password");
    assert_eq!(element(&tree, "e11").states, ["checked"]);
    assert_eq!(element(&tree, "e14").states, ["disabled"]);
    assert_eq!(element(&tree, "e19").states, ["checked"]);
    assert_eq!(element(&tree, "e21").states, ["selected"]);
    assert!(element(&tree, "e13").states.is_empty());
    assert!(element(&tree, "e13").value.is_empty());
}

#[test]
fn bounds_are_read_from_the_two_corners() {
    let tree = login();

    let sign_in = element(&tree, "e13").bounds.unwrap();
    assert_eq!(
        sign_in,
        Bounds {
            x: 64,
            y: 1100,
            width: 952,
            height: 132
        }
    );
    assert_eq!(sign_in.center(), (540, 1166));
    assert!(element(&tree, "e22").bounds.unwrap().is_empty());
}

#[test]
fn the_compacted_login_screen_reads_as_an_outline() {
    assert_eq!(login().compact().outline(), LOGIN_OUTLINE);
}

#[test]
fn an_empty_text_field_showing_its_hint_has_no_value() {
    let field = single(r#"class="android.widget.EditText" text="Search" hint="Search""#);

    assert_eq!(field.role, "textbox");
    assert_eq!(field.name, "Search");
    assert_eq!(field.value, "");
}

#[test]
fn only_an_unnamed_pressable_view_turns_into_a_button() {
    let pressable = single(r#"class="android.view.View" clickable="true" bounds="[0,0][10,10]""#);
    let named = single(r#"class="android.view.View" clickable="true" content-desc="Close""#);
    let passive = single(r#"class="androidx.compose.ui.platform.ComposeView""#);
    let nameless = single(r#"text="""#);

    assert_eq!(pressable.role, "button");
    assert_eq!(
        (named.role.as_str(), named.name.as_str()),
        ("view", "Close")
    );
    assert_eq!(passive.role, "view");
    assert_eq!(nameless.role, "view");
}

#[test]
fn every_state_is_reported_in_a_fixed_order() {
    let node = single(
        r#"class="android.widget.Spinner" enabled="false" password="true" focused="true" selected="true" checked="true""#,
    );

    assert_eq!(node.role, "spinner");
    assert_eq!(
        node.states,
        ["checked", "selected", "focused", "password", "disabled"]
    );
}

#[test]
fn bounds_that_are_not_two_corners_are_left_out() {
    assert_eq!(single(r#"bounds="[0,0][10]""#).bounds, None);
    assert_eq!(single(r#"bounds="somewhere""#).bounds, None);
    assert_eq!(
        single(r#"bounds="[-40,12][60,112]""#).bounds,
        Some(Bounds {
            x: -40,
            y: 12,
            width: 100,
            height: 100
        })
    );
}

#[test]
fn an_empty_hierarchy_is_an_empty_screen() {
    let tree = parse_dump(r#"<hierarchy rotation="0" />"#).unwrap();

    assert_eq!(tree, Node::new("screen"));
}

#[test]
fn broken_xml_is_a_parse_error() {
    let cut_short = LOGIN.split("Sign in").next().unwrap();
    for xml in [cut_short, "", "ERROR: could not get idle state."] {
        let error = parse_dump(xml).unwrap_err();
        assert!(matches!(&error, DeviceError::Parse(_)), "{error:?}");
        assert!(
            error
                .to_string()
                .starts_with("unreadable answer: the UI dump is not XML")
        );
    }
}

#[test]
fn another_document_is_a_parse_error() {
    let error = parse_dump("<html><node /></html>").unwrap_err();

    assert_eq!(
        error.to_string(),
        "unreadable answer: the UI dump starts with <html>, not <hierarchy>"
    );
}
