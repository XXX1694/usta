use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use gpui_kit::{App, KeyBinding};

const PLACES: [&str; 2] = ["Input", "TextView"];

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
}
