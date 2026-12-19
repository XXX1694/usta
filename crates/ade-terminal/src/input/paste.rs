use super::InputModes;

const PASTE_START: &str = "\x1b[200~";
const PASTE_END: &str = "\x1b[201~";

pub fn encode_paste(text: &str, modes: InputModes) -> Vec<u8> {
    if modes.bracketed_paste {
        let cleaned = text.replace(['\x1b', '\x03'], "");
        return format!("{PASTE_START}{cleaned}{PASTE_END}").into_bytes();
    }
    text.replace("\r\n", "\r").replace('\n', "\r").into_bytes()
}

pub fn encode_focus(focused: bool, modes: InputModes) -> Option<Vec<u8>> {
    if !modes.focus_events {
        return None;
    }
    Some(if focused { b"\x1b[I" } else { b"\x1b[O" }.to_vec())
}
