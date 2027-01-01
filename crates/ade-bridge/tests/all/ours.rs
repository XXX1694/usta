use std::path::Path;

use ade_core::deeds;
use ade_core::guard::ON_A_PHONE;

use crate::install::{installer, settings};

fn passes_unjudged(root: &Path) -> Vec<String> {
    let written = settings(root);
    let matcher = written["hooks"]["PreToolUse"][3]["matcher"]
        .as_str()
        .unwrap();
    let passed = matcher.strip_prefix("^(?!(").unwrap();
    let passed = passed.strip_suffix(")$)").unwrap();
    passed.split('|').map(str::to_owned).collect()
}

#[test]
fn only_a_tool_of_our_catalogue_by_its_whole_name_passes_the_guard_unjudged() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    installer(home.path()).install(project.path()).unwrap();
    let passed = passes_unjudged(project.path());
    let is_a_whole_name = |name: &String| {
        let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
        !name.is_empty() && name.chars().all(plain)
    };
    for name in &passed {
        assert!(is_a_whole_name(name), "{name} is a pattern, not a name");
    }
    let reaches_the_guard = |tool: &str| !passed.iter().any(|name| name == tool);
    for tool in deeds::own_tools() {
        let judged = tool == "open_app" || ON_A_PHONE.contains(&tool);
        let spoken = deeds::spoken(tool);
        assert_eq!(reaches_the_guard(&spoken), judged, "{spoken}");
    }
    for tool in [
        "mcp__usta__x__draw_picture",
        "mcp__usta___draw_picture",
        "mcp__usta__no_such_tool",
        "mcp__Usta__draw_picture",
        "mcp__ust\u{430}__draw_picture",
        "mcp__usta__draw_picture__extra",
        "mcp__usta__x__get_notes",
        "mcp__usta__",
    ] {
        assert!(reaches_the_guard(tool), "{tool} never reaches the guard");
    }
}
