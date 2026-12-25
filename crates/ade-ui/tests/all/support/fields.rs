use gpui_kit::component::input::{
    Copy, Cut, DeleteToBeginningOfLine, DeleteToEndOfLine, DeleteToPreviousWordStart, MoveEnd,
    MoveHome, MoveToEnd, MoveToStart, Paste, Redo, SelectAll, SelectToEndOfLine,
    SelectToStartOfLine, Undo,
};
use gpui_kit::{App, KeyBinding};

pub fn have_the_keys_of_the_mac(cx: &mut App) {
    const HERE: Option<&str> = Some("Input");
    if cfg!(target_os = "macos") {
        return;
    }
    cx.bind_keys([
        KeyBinding::new("cmd-a", SelectAll, HERE),
        KeyBinding::new("cmd-c", Copy, HERE),
        KeyBinding::new("cmd-x", Cut, HERE),
        KeyBinding::new("cmd-v", Paste, HERE),
        KeyBinding::new("cmd-z", Undo, HERE),
        KeyBinding::new("cmd-shift-z", Redo, HERE),
        KeyBinding::new("cmd-up", MoveToStart, HERE),
        KeyBinding::new("cmd-down", MoveToEnd, HERE),
        KeyBinding::new("cmd-left", MoveHome, HERE),
        KeyBinding::new("cmd-right", MoveEnd, HERE),
        KeyBinding::new("shift-cmd-left", SelectToStartOfLine, HERE),
        KeyBinding::new("shift-cmd-right", SelectToEndOfLine, HERE),
        KeyBinding::new("cmd-backspace", DeleteToBeginningOfLine, HERE),
        KeyBinding::new("cmd-delete", DeleteToEndOfLine, HERE),
        KeyBinding::new("alt-backspace", DeleteToPreviousWordStart, HERE),
    ]);
}
