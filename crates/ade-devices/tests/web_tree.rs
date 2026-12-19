#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_devices::web::convert_tree;
use serde_json::Value;

const EXPECTED: &str = r#"- page "Tip calculator" (focused) [e5]
  - heading "Tip calculator" (level 1) [e12]
  - form [e1]
    - text "Bill amount" [e15]
    - textbox "Bill amount" [e2]
    - text "Tip" [e18]
    - combobox "Tip" value="15%" (collapsed) [e3]
      - option "10%" [e20]
      - option "15%" (selected) [e21]
      - option "20%" [e22]
    - checkbox "Round up" [e4]
    - button "Calculate" [e25]
    - button "Reset" [e8]
  - status [e9]
    - text "Enter a bill amount" [e28]
  - link "About this calculator" [e29]
"#;

#[test]
fn a_page_becomes_a_short_outline_with_a_reference_per_element() {
    let recorded: Value =
        serde_json::from_str(include_str!("fixtures/tip-calculator-ax.json")).unwrap();
    let tree = convert_tree(recorded["nodes"].as_array().unwrap());

    assert_eq!(tree.outline(), EXPECTED);
    assert_eq!(tree.find("e25").unwrap().name, "Calculate");
    assert!(tree.find("e10").is_none());
    assert!(tree.count() < recorded["nodes"].as_array().unwrap().len());
}

#[test]
fn the_outline_is_also_plain_data() {
    let recorded: Value =
        serde_json::from_str(include_str!("fixtures/tip-calculator-ax.json")).unwrap();
    let tree = convert_tree(recorded["nodes"].as_array().unwrap());
    let json = serde_json::to_value(&tree).unwrap();

    assert_eq!(json["role"], "page");
    assert_eq!(json["children"][1]["children"][1]["ref"], "e2");
    assert!(json["children"][1].get("name").is_none());
}

#[test]
fn an_empty_answer_is_an_empty_page() {
    assert_eq!(convert_tree(&[]).outline(), "- page\n");
}
