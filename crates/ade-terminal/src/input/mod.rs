mod keys;
mod mouse;
mod paste;

pub use keys::{Key, KeyPress, Mods, encode_key};
pub use mouse::{MouseAction, MouseButton, MouseReport, encode_mouse, wheel_as_keys};
pub use paste::{encode_focus, encode_paste};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputModes {
    pub app_cursor: bool,
    pub bracketed_paste: bool,
    pub focus_events: bool,
    pub alt_screen: bool,
    pub alternate_scroll: bool,
    pub mouse_click: bool,
    pub mouse_drag: bool,
    pub mouse_motion: bool,
    pub mouse_sgr: bool,
    pub mouse_utf8: bool,
}

impl InputModes {
    pub fn reports_mouse(self) -> bool {
        self.mouse_click || self.mouse_drag || self.mouse_motion
    }
}
