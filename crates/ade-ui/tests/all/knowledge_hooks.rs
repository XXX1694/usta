use ade_ui::project::knowledge::Fold;
use gpui_kit::TestAppContext;

use crate::knowledge::{reader, write};

const TWICE: &str = r#"{ "hooks": { "Stop": [
    { "hooks": [{ "command": "look.sh" }, { "command": "tidy.sh" }] }
], "PreCompact": [{ "hooks": [{ "command": "keep.sh" }] }] } }"#;

#[gpui_kit::test]
fn hooks_of_one_event_and_one_owner_are_one_row_with_their_number(cx: &mut TestAppContext) {
    let (reader, cx) = reader(
        |project, _| drop(write(project, ".claude/settings.json", TWICE)),
        cx,
    );
    reader.unfold(Fold::Hooks, cx);
    let lines = reader.lines(cx);
    let named = |name: &str| lines.iter().filter(|line| line.name == name).count();
    assert_eq!((named("Stop"), named("Stop ×2")), (0, 1), "{lines:#?}");
    assert_eq!(named("PreCompact"), 1);
    let both = lines.iter().find(|line| line.name == "Stop ×2").unwrap();
    assert_eq!(both.hint.as_deref(), Some("look.sh\ntidy.sh"));
}
