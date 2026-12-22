use crate::device::Key;
use crate::error::DeviceError;

const HOST_FILES: &str = "file";
const NO_KEY: &str = "has no key for the character";
const NO_OPENER: &str = "(domain=LSApplicationWorkspaceErrorDomain, code=115)";
const NO_CONTAINER: &str = "(domain=NSPOSIXErrorDomain, code=2)";

pub(super) const LAUNCH: &str = "launch";
pub(super) const PASTE: [&str; 5] = ["key-combo", "--modifiers", "227", "--key", "25"];

pub(super) fn has_no_key(error: &DeviceError) -> bool {
    matches!(error, DeviceError::Failed { detail, .. } if detail.contains(NO_KEY))
}

pub(super) fn has_no_container(error: &DeviceError) -> bool {
    matches!(error, DeviceError::Failed { detail, .. } if detail.contains(NO_CONTAINER))
}

pub(super) fn unopened(target: &str, error: DeviceError) -> DeviceError {
    let nobody = matches!(&error, DeviceError::Failed { detail, .. } if detail.contains(NO_OPENER));
    match target.split_once(':') {
        Some((scheme, _)) if nobody => DeviceError::Refused(format!(
            "no app on this simulator opens {scheme}: addresses"
        )),
        _ => error,
    }
}

pub(super) fn opening(target: &str) -> Result<&'static str, DeviceError> {
    if reads_host_files(target) {
        return Err(DeviceError::Refused(format!(
            "cannot open {target:?}: a simulator reads this Mac's files through file addresses"
        )));
    }
    if is_address(target) {
        Ok("openurl")
    } else if is_bundle(target) {
        Ok(LAUNCH)
    } else {
        Err(DeviceError::Refused(format!(
            "cannot open {target:?}: give an address with a scheme or a bundle identifier"
        )))
    }
}

pub(super) fn launching_in(language: &str) -> [String; 5] {
    let plain: String = language
        .chars()
        .filter(|letter| letter.is_ascii_alphanumeric() || *letter == '-')
        .collect();
    [
        "--terminate-running-process".to_owned(),
        "-AppleLanguages".to_owned(),
        format!("({plain})"),
        "-AppleLocale".to_owned(),
        plain.replace('-', "_"),
    ]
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
