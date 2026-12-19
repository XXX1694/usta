use super::InputModes;
use super::keys::Mods;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
    WheelUp,
    WheelDown,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseAction {
    Press,
    Release,
    Motion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseReport {
    pub button: MouseButton,
    pub action: MouseAction,
    pub mods: Mods,
    pub column: usize,
    pub row: usize,
}

const LEGACY_LIMIT: usize = 222;
const UTF8_LIMIT: usize = 2014;

pub fn encode_mouse(report: MouseReport, modes: InputModes) -> Option<Vec<u8>> {
    if !wanted(report, modes) {
        return None;
    }
    let code = button_code(report);
    if modes.mouse_sgr {
        let suffix = if report.action == MouseAction::Release {
            'm'
        } else {
            'M'
        };
        return Some(
            format!(
                "\x1b[<{code};{};{}{suffix}",
                report.column + 1,
                report.row + 1
            )
            .into_bytes(),
        );
    }
    let code = if report.action == MouseAction::Release {
        3 + modifier_bits(report.mods)
    } else {
        code
    };
    let limit = if modes.mouse_utf8 {
        UTF8_LIMIT
    } else {
        LEGACY_LIMIT
    };
    if report.column > limit || report.row > limit {
        return None;
    }
    let mut out = b"\x1b[M".to_vec();
    out.push(32 + code);
    push_position(&mut out, report.column, modes.mouse_utf8);
    push_position(&mut out, report.row, modes.mouse_utf8);
    Some(out)
}

pub fn wheel_as_keys(up: bool, lines: usize, modes: InputModes) -> Option<Vec<u8>> {
    if !modes.alt_screen || !modes.alternate_scroll || modes.reports_mouse() || lines == 0 {
        return None;
    }
    let introducer = if modes.app_cursor { b'O' } else { b'[' };
    let letter = if up { b'A' } else { b'B' };
    let mut out = Vec::with_capacity(lines * 3);
    for _ in 0..lines {
        out.extend_from_slice(&[0x1b, introducer, letter]);
    }
    Some(out)
}

fn wanted(report: MouseReport, modes: InputModes) -> bool {
    match report.action {
        MouseAction::Press | MouseAction::Release => modes.reports_mouse(),
        MouseAction::Motion if report.button == MouseButton::None => modes.mouse_motion,
        MouseAction::Motion => modes.mouse_drag || modes.mouse_motion,
    }
}

fn button_code(report: MouseReport) -> u8 {
    let base = match report.button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
        MouseButton::None => 3,
        MouseButton::WheelUp => 64,
        MouseButton::WheelDown => 65,
    };
    let motion = if report.action == MouseAction::Motion {
        32
    } else {
        0
    };
    base + motion + modifier_bits(report.mods)
}

fn modifier_bits(mods: Mods) -> u8 {
    4 * u8::from(mods.shift) + 8 * u8::from(mods.alt) + 16 * u8::from(mods.ctrl)
}

fn push_position(out: &mut Vec<u8>, position: usize, utf8: bool) {
    let value = u32::try_from(position + 33).unwrap_or(u32::MAX);
    match char::from_u32(value) {
        Some(character) if utf8 && value >= 128 => {
            let mut encoded = [0; 4];
            out.extend_from_slice(character.encode_utf8(&mut encoded).as_bytes());
        }
        _ => out.push(u8::try_from(value).unwrap_or(u8::MAX)),
    }
}
