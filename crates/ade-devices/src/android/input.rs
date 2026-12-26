use crate::device::Key;
use crate::error::DeviceError;

const WEB_SCHEMES: [&str; 2] = ["http://", "https://"];
const VIEW_ACTION: &str = "android.intent.action.VIEW";
const IN_ITS_OWN_TAB: [&str; 3] = ["--es", "com.android.browser.application_id", "usta"];
const LAUNCHER: &str = "android.intent.category.LAUNCHER";
const TYPED_SPACE: &str = "%s";
const COMPLAINTS: [&str; 2] = ["Error", "** No activities found"];

pub(super) fn opening(target: &str) -> Result<Vec<String>, DeviceError> {
    let target = target.trim();
    let words = if is_web_address(target) {
        let address = quoted(target);
        let page = ["am", "start", "-a", VIEW_ACTION, "-d", &address];
        owned(&[&page[..], &IN_ITS_OWN_TAB].concat())
    } else if is_component(target) {
        owned(&["am", "start", "-n", &guarded(target)])
    } else if is_package(target) {
        owned(&["monkey", "-p", target, "-c", LAUNCHER, "1"])
    } else {
        return Err(DeviceError::Refused(format!(
            "cannot open {target:?}: give an http(s) address, a package name or package/.Activity"
        )));
    };
    Ok(words)
}

pub(super) fn package_in(target: &str) -> Option<&str> {
    let target = target.trim();
    is_package(target).then_some(target)
}

pub(super) fn package_of(target: &str) -> Option<&str> {
    let target = target.trim();
    if is_component(target) {
        target.split_once('/').map(|(package, _)| package)
    } else {
        package_in(target)
    }
}

pub(super) fn complaint(said: &str) -> Option<String> {
    let complaints: Vec<&str> = said
        .lines()
        .map(str::trim)
        .filter(|line| COMPLAINTS.iter().any(|start| line.starts_with(start)))
        .map(|line| line.trim_start_matches(['*', ' ']))
        .collect();
    (!complaints.is_empty()).then(|| complaints.join(" / "))
}

pub(super) fn spoken(words: &[&str]) -> String {
    let command: Vec<&str> = words
        .iter()
        .copied()
        .take_while(|word| !word.starts_with('-'))
        .collect();
    command.join(" ")
}

pub(super) fn typed(text: &str) -> Result<Vec<String>, DeviceError> {
    if !text.is_ascii() {
        return Err(DeviceError::Refused(
            "adb can type ASCII text only".to_owned(),
        ));
    }
    Ok(pieces(text)
        .into_iter()
        .map(|piece| quoted(&piece.replace(' ', TYPED_SPACE)))
        .collect())
}

pub(super) fn keycode(key: Key) -> &'static str {
    match key {
        Key::Enter => "66",
        Key::Tab => "61",
        Key::Escape => "111",
        Key::Backspace => "67",
        Key::Back => "4",
        Key::Home => "3",
    }
}

fn pieces(text: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(TYPED_SPACE) {
        let (head, tail) = rest.split_at(at + 1);
        pieces.push(head);
        rest = tail;
    }
    if !rest.is_empty() {
        pieces.push(rest);
    }
    pieces
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn guarded(word: &str) -> String {
    if word.contains('$') {
        quoted(word)
    } else {
        word.to_owned()
    }
}

fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn is_web_address(target: &str) -> bool {
    let lowered = target.to_ascii_lowercase();
    WEB_SCHEMES
        .iter()
        .filter_map(|scheme| lowered.strip_prefix(scheme))
        .any(|rest| !rest.is_empty())
        && !target
            .chars()
            .any(|letter| letter.is_whitespace() || letter.is_control())
}

fn is_package(target: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    target.contains('.')
        && target
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(plain))
}

fn is_component(target: &str) -> bool {
    let named = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '.' | '$');
    target.split_once('/').is_some_and(|(package, activity)| {
        is_package(package) && !activity.is_empty() && activity.chars().all(named)
    })
}
