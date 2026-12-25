use gpui_kit::component::input::{
    Copy, Cut, DeleteToBeginningOfLine, DeleteToEndOfLine, DeleteToPreviousWordStart, Enter,
    MoveEnd, MoveHome, MoveToEnd, MoveToStart, Paste, Redo, SelectAll, SelectToEndOfLine,
    SelectToStartOfLine, Undo,
};
use gpui_kit::{App, KeyBinding};

const FIELD: &str = "Input";
const PLACES: [&str; 2] = [FIELD, "TextView"];

pub fn have_the_keys_of_a_mac(cx: &mut App) {
    if cfg!(target_os = "macos") {
        return;
    }
    for place in PLACES.map(Some) {
        cx.bind_keys([
            KeyBinding::new("cmd-a", SelectAll, place),
            KeyBinding::new("cmd-c", Copy, place),
            KeyBinding::new("cmd-x", Cut, place),
            KeyBinding::new("cmd-v", Paste, place),
            KeyBinding::new("cmd-z", Undo, place),
            KeyBinding::new("cmd-shift-z", Redo, place),
        ]);
    }
    let field = Some(FIELD);
    let confirms = Enter {
        secondary: true,
        shift: false,
    };
    cx.bind_keys([
        KeyBinding::new("cmd-enter", confirms, field),
        KeyBinding::new("cmd-up", MoveToStart, field),
        KeyBinding::new("cmd-down", MoveToEnd, field),
        KeyBinding::new("cmd-left", MoveHome, field),
        KeyBinding::new("cmd-right", MoveEnd, field),
        KeyBinding::new("shift-cmd-left", SelectToStartOfLine, field),
        KeyBinding::new("shift-cmd-right", SelectToEndOfLine, field),
        KeyBinding::new("cmd-backspace", DeleteToBeginningOfLine, field),
        KeyBinding::new("cmd-delete", DeleteToEndOfLine, field),
        KeyBinding::new("alt-backspace", DeleteToPreviousWordStart, field),
    ]);
}
