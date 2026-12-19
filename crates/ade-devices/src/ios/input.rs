use crate::device::Key;
use crate::error::DeviceError;

const HOST_FILES: &str = "file";

pub(super) fn opening(target: &str) -> Result<&'static str, DeviceError> {
    if reads_host_files(target) {
        return Err(DeviceError::Refused(format!(
            "cannot open {target:?}: a simulator reads this Mac's files through file addresses"
        )));
    }
    if is_address(target) {
        Ok("openurl")
    } else if is_bundle(target) {
        Ok("launch")
    } else {
        Err(DeviceError::Refused(format!(
            "cannot open {target:?}: give an address with a scheme or a bundle identifier"
        )))
    }
}

pub(super) fn keystroke(key: Key) -> Result<[&'static str; 2], DeviceError> {
    match key {
        Key::Enter => Ok(["key", "40"]),
        Key::Tab => Ok(["key", "43"]),
        Key::Escape => Ok(["key", "41"]),
        Key::Backspace => Ok(["key", "42"]),
        Key::Home => Ok(["button", "home"]),
        Key::Back => Err(DeviceError::Unsupported("back")),
    }
}

fn is_address(target: &str) -> bool {
    let unbroken = !target
        .chars()
        .any(|letter| letter.is_whitespace() || letter.is_control());
    unbroken
        && target
            .split_once(':')
            .is_some_and(|(scheme, rest)| is_scheme(scheme) && !rest.is_empty())
}

fn reads_host_files(target: &str) -> bool {
    target
        .trim_start()
        .split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case(HOST_FILES))
}

fn is_scheme(scheme: &str) -> bool {
    let allowed =
        |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '+' | '.' | '-');
    scheme.starts_with(|first: char| first.is_ascii_alphabetic()) && scheme.chars().all(allowed)
}

fn is_bundle(target: &str) -> bool {
    let allowed =
        |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-');
    target.contains('.')
        && target.starts_with(|first: char| first.is_ascii_alphanumeric())
        && target.chars().all(allowed)
}
