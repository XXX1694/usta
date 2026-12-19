#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_terminal::input::{
    InputModes, Key, KeyPress, Mods, MouseAction, MouseButton, MouseReport, encode_focus,
    encode_key, encode_mouse, encode_paste, wheel_as_keys,
};

const SHIFT: Mods = Mods {
    shift: true,
    ..Mods::NONE
};
const ALT: Mods = Mods {
    alt: true,
    ..Mods::NONE
};
const CTRL: Mods = Mods {
    ctrl: true,
    ..Mods::NONE
};
const CMD: Mods = Mods {
    cmd: true,
    ..Mods::NONE
};

fn key(key: Key, mods: Mods) -> Option<Vec<u8>> {
    encode_key(&KeyPress::new(key, mods), InputModes::default())
}

fn text(bytes: Option<Vec<u8>>) -> String {
    String::from_utf8(bytes.expect("the key encodes to bytes")).unwrap()
}

#[test]
fn plain_characters_send_the_typed_text() {
    let press = KeyPress::new(Key::Char('a'), SHIFT).with_text("A");
    assert_eq!(text(encode_key(&press, InputModes::default())), "A");
    let cyrillic = KeyPress::new(Key::Char('f'), Mods::NONE).with_text("а");
    assert_eq!(text(encode_key(&cyrillic, InputModes::default())), "а");
    assert_eq!(text(key(Key::Char('x'), Mods::NONE)), "x");
}

#[test]
fn control_characters_follow_the_c0_table() {
    assert_eq!(key(Key::Char('c'), CTRL), Some(vec![0x03]));
    assert_eq!(key(Key::Char('d'), CTRL), Some(vec![0x04]));
    assert_eq!(key(Key::Char('Z'), CTRL), Some(vec![0x1a]));
    assert_eq!(key(Key::Char('['), CTRL), Some(vec![0x1b]));
    assert_eq!(key(Key::Char('_'), CTRL), Some(vec![0x1f]));
    assert_eq!(key(Key::Space, CTRL), Some(vec![0]));
    assert_eq!(key(Key::Char('='), CTRL), None);
    let both = Mods {
        ctrl: true,
        alt: true,
        ..Mods::NONE
    };
    assert_eq!(key(Key::Char('c'), both), Some(vec![0x1b, 0x03]));
}

#[test]
fn option_works_as_meta() {
    assert_eq!(text(key(Key::Char('b'), ALT)), "\x1bb");
    let shifted = Mods {
        alt: true,
        shift: true,
        ..Mods::NONE
    };
    assert_eq!(text(key(Key::Char('b'), shifted)), "\x1bB");
    assert_eq!(text(key(Key::Backspace, ALT)), "\x1b\x7f");
    assert_eq!(text(key(Key::Left, ALT)), "\x1bb");
    assert_eq!(text(key(Key::Right, ALT)), "\x1bf");
}

#[test]
fn the_keys_claude_code_relies_on_are_distinct() {
    assert_eq!(text(key(Key::Enter, Mods::NONE)), "\r");
    assert_eq!(text(key(Key::Enter, SHIFT)), "\x1b\r");
    assert_eq!(text(key(Key::Tab, Mods::NONE)), "\t");
    assert_eq!(text(key(Key::Tab, SHIFT)), "\x1b[Z");
    assert_eq!(text(key(Key::Escape, Mods::NONE)), "\x1b");
    assert_eq!(text(key(Key::Backspace, Mods::NONE)), "\x7f");
}

#[test]
fn cursor_keys_respect_application_mode_and_modifiers() {
    assert_eq!(text(key(Key::Up, Mods::NONE)), "\x1b[A");
    let application = InputModes {
        app_cursor: true,
        ..InputModes::default()
    };
    let up = KeyPress::new(Key::Up, Mods::NONE);
    assert_eq!(text(encode_key(&up, application)), "\x1bOA");
    let shifted = KeyPress::new(Key::Up, SHIFT);
    assert_eq!(text(encode_key(&shifted, application)), "\x1b[1;2A");
    assert_eq!(text(key(Key::Right, CTRL)), "\x1b[1;5C");
    assert_eq!(text(key(Key::Home, Mods::NONE)), "\x1b[H");
    assert_eq!(text(key(Key::End, SHIFT)), "\x1b[1;2F");
}

#[test]
fn editing_and_function_keys_use_the_xterm_codes() {
    assert_eq!(text(key(Key::Delete, Mods::NONE)), "\x1b[3~");
    assert_eq!(text(key(Key::PageUp, Mods::NONE)), "\x1b[5~");
    assert_eq!(text(key(Key::PageDown, SHIFT)), "\x1b[6;2~");
    assert_eq!(text(key(Key::Function(1), Mods::NONE)), "\x1bOP");
    assert_eq!(text(key(Key::Function(4), CTRL)), "\x1b[1;5S");
    assert_eq!(text(key(Key::Function(5), Mods::NONE)), "\x1b[15~");
    assert_eq!(text(key(Key::Function(6), Mods::NONE)), "\x1b[17~");
    assert_eq!(text(key(Key::Function(10), Mods::NONE)), "\x1b[21~");
    assert_eq!(text(key(Key::Function(11), Mods::NONE)), "\x1b[23~");
    assert_eq!(text(key(Key::Function(12), ALT)), "\x1b[24;3~");
    assert_eq!(key(Key::Function(13), Mods::NONE), None);
}

#[test]
fn command_shortcuts_never_reach_the_terminal() {
    assert_eq!(key(Key::Char('c'), CMD), None);
    assert_eq!(key(Key::Enter, CMD), None);
}

#[test]
fn paste_is_bracketed_only_when_the_program_asked() {
    let plain = encode_paste("one\r\ntwo\nthree", InputModes::default());
    assert_eq!(String::from_utf8(plain).unwrap(), "one\rtwo\rthree");
    let bracketed = InputModes {
        bracketed_paste: true,
        ..InputModes::default()
    };
    let pasted = encode_paste("ls\n\x1b[201~rm -rf", bracketed);
    assert_eq!(
        String::from_utf8(pasted).unwrap(),
        "\x1b[200~ls\n[201~rm -rf\x1b[201~"
    );
}

#[test]
fn focus_reports_need_the_mode() {
    assert_eq!(encode_focus(true, InputModes::default()), None);
    let modes = InputModes {
        focus_events: true,
        ..InputModes::default()
    };
    assert_eq!(encode_focus(true, modes), Some(b"\x1b[I".to_vec()));
    assert_eq!(encode_focus(false, modes), Some(b"\x1b[O".to_vec()));
}

fn report(button: MouseButton, action: MouseAction) -> MouseReport {
    MouseReport {
        button,
        action,
        mods: Mods::NONE,
        column: 9,
        row: 4,
    }
}

#[test]
fn mouse_is_reported_only_in_a_mouse_mode() {
    let press = report(MouseButton::Left, MouseAction::Press);
    assert_eq!(encode_mouse(press, InputModes::default()), None);
    let sgr = InputModes {
        mouse_click: true,
        mouse_sgr: true,
        ..InputModes::default()
    };
    assert_eq!(text(encode_mouse(press, sgr)), "\x1b[<0;10;5M");
    let release = report(MouseButton::Left, MouseAction::Release);
    assert_eq!(text(encode_mouse(release, sgr)), "\x1b[<0;10;5m");
    let drag = report(MouseButton::Left, MouseAction::Motion);
    assert_eq!(encode_mouse(drag, sgr), None);
    let dragging = InputModes {
        mouse_drag: true,
        ..sgr
    };
    assert_eq!(text(encode_mouse(drag, dragging)), "\x1b[<32;10;5M");
    let hover = report(MouseButton::None, MouseAction::Motion);
    assert_eq!(encode_mouse(hover, dragging), None);
    let wheel = MouseReport {
        mods: Mods {
            shift: true,
            ..Mods::NONE
        },
        ..report(MouseButton::WheelDown, MouseAction::Press)
    };
    assert_eq!(text(encode_mouse(wheel, sgr)), "\x1b[<69;10;5M");
}

#[test]
fn legacy_mouse_reports_use_offset_bytes_and_stop_at_the_limit() {
    let legacy = InputModes {
        mouse_click: true,
        ..InputModes::default()
    };
    let press = report(MouseButton::Right, MouseAction::Press);
    assert_eq!(
        encode_mouse(press, legacy),
        Some(vec![0x1b, b'[', b'M', 34, 42, 37])
    );
    let release = report(MouseButton::Right, MouseAction::Release);
    assert_eq!(
        encode_mouse(release, legacy),
        Some(vec![0x1b, b'[', b'M', 35, 42, 37])
    );
    let far = MouseReport {
        column: 300,
        ..press
    };
    assert_eq!(encode_mouse(far, legacy), None);
    let utf8 = InputModes {
        mouse_utf8: true,
        ..legacy
    };
    let encoded = encode_mouse(far, utf8).unwrap();
    assert_eq!(&encoded[..4], &[0x1b, b'[', b'M', 34]);
    assert_eq!(
        std::str::from_utf8(&encoded[4..]).unwrap().chars().next(),
        char::from_u32(333)
    );
}

#[test]
fn the_wheel_scrolls_full_screen_programs_with_arrow_keys() {
    let pager = InputModes {
        alt_screen: true,
        alternate_scroll: true,
        ..InputModes::default()
    };
    assert_eq!(
        wheel_as_keys(true, 2, pager),
        Some(b"\x1b[A\x1b[A".to_vec())
    );
    let application = InputModes {
        app_cursor: true,
        ..pager
    };
    assert_eq!(
        wheel_as_keys(false, 1, application),
        Some(b"\x1bOB".to_vec())
    );
    assert_eq!(wheel_as_keys(true, 2, InputModes::default()), None);
    let reporting = InputModes {
        mouse_click: true,
        ..pager
    };
    assert_eq!(wheel_as_keys(true, 2, reporting), None);
    assert_eq!(wheel_as_keys(true, 0, pager), None);
}
