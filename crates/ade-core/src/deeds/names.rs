use ade_words::{self as say, Tongue, said_in};
use serde_json::Value;

use super::whose::{SERVER, namesake, spelled_out};

const WEB: &str = "web";
const LONG_ID: usize = 12;

type App = (&'static str, fn() -> &'static str);

const APPS: [App; 9] = [
    ("com.apple.preferences", say::deeds::settings_app),
    ("com.apple.mobilesafari", || "Safari"),
    ("com.apple.mobilesms", say::deeds::messages_app),
    ("com.apple.mobileslideshow", say::deeds::photos_app),
    ("com.apple.springboard", say::deeds::the_home_screen),
    ("com.apple.appstore", || "App Store"),
    ("com.android.vending", || "Play Store"),
    ("com.google.android.gm", || "Gmail"),
    ("com.google.android.googlequicksearchbox", || "Google"),
];
const SAYS_NOTHING: [&str; 11] = [
    "app",
    "apps",
    "application",
    "mobile",
    "android",
    "ios",
    "debug",
    "dev",
    "staging",
    "beta",
    "release",
];
const SPELLED: [(&str, &str); 3] = [
    ("github", "GitHub"),
    ("gitlab", "GitLab"),
    ("chatgpt", "ChatGPT"),
];

fn english(word: fn() -> &'static str) -> &'static str {
    said_in(Tongue::English, word)
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn spaced(text: &str) -> String {
    let mut words = String::with_capacity(text.len() + 4);
    let mut before = ' ';
    for letter in text.chars() {
        let letter = if matches!(letter, '_' | '-' | '.') {
            ' '
        } else {
            letter
        };
        if letter.is_uppercase() && before.is_lowercase() {
            words.push(' ');
        }
        words.push(letter);
        before = letter;
    }
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn lowered(words: &str) -> String {
    let is_short_form = |word: &str| word.len() > 1 && !word.chars().any(char::is_lowercase);
    let lower = |word: &str| match is_short_form(word) {
        true => word.to_owned(),
        false => word.to_lowercase(),
    };
    words.split(' ').map(lower).collect::<Vec<_>>().join(" ")
}

pub fn is_an_id(text: &str) -> bool {
    let is_reference = text.len() > 1
        && text.starts_with('e')
        && text[1..].chars().all(|letter| letter.is_ascii_digit());
    let bare: String = text.chars().filter(|letter| *letter != '-').collect();
    let digits = bare.chars().filter(char::is_ascii_digit).count();
    let is_long = bare.len() >= LONG_ID
        && digits >= 2
        && bare.chars().all(|letter| letter.is_ascii_hexdigit());
    is_reference || is_long
}

pub fn device(id: &str) -> String {
    let (kind, name) = id.split_once(':').unwrap_or((id, ""));
    let unnamed = match kind {
        WEB | "" => return english(say::deeds::a_web_page).to_owned(),
        "ios" => english(say::deeds::an_ios_simulator),
        "android" => english(say::deeds::an_android_emulator),
        _ => return spoken_device(id),
    };
    if name.is_empty() || is_an_id(name) || name.starts_with("emulator-") {
        unnamed.to_owned()
    } else {
        spoken_device(name)
    }
}

pub fn spoken_device(name: &str) -> String {
    let mut words: Vec<&str> = name
        .split(|letter: char| letter == '_' || letter.is_whitespace())
        .filter(|word| !word.is_empty())
        .collect();
    let is_level = |word: &str| {
        let level = word.strip_prefix("API").unwrap_or_default();
        word == "API" || (!level.is_empty() && level.chars().all(|it| it.is_ascii_digit()))
    };
    while words.len() > 1 && words.last().is_some_and(|word| is_level(word)) {
        words.pop();
    }
    words.join(" ")
}

pub fn app(target: &str) -> Option<String> {
    let target = target.trim();
    let address = ["https://", "http://"]
        .into_iter()
        .find_map(|scheme| target.strip_prefix(scheme));
    if let Some(address) = address {
        return Some(address.trim_end_matches('/').to_owned());
    }
    if target.contains("://") || target.starts_with("localhost") {
        return Some(target.trim_end_matches('/').to_owned());
    }
    let package = target.split('/').next().unwrap_or(target);
    let known = package.to_lowercase();
    if let Some((_, name)) = APPS.iter().find(|(id, _)| *id == known) {
        return Some(english(*name).to_owned());
    }
    let parts: Vec<&str> = package.split('.').filter(|part| !part.is_empty()).collect();
    if parts.len() == 2 {
        return Some(target.to_owned());
    }
    let says = |part: &&&str| !SAYS_NOTHING.contains(&part.to_lowercase().as_str());
    let name = parts.iter().rev().find(says).or(parts.last())?;
    Some(capitalized(&name.replace(['_', '-'], " ")))
}

pub fn key(name: &str) -> String {
    capitalized(&spaced(name))
}

pub fn direction(from: (i32, i32), to: (i32, i32)) -> &'static str {
    let (across, down) = (to.0 - from.0, to.1 - from.1);
    match (across.abs() > down.abs(), across > 0, down > 0) {
        (true, true, _) => english(say::deeds::right),
        (true, false, _) => english(say::deeds::left),
        (false, _, true) => english(say::deeds::down),
        (false, _, false) => english(say::deeds::up),
    }
}

pub(super) fn numbers(text: &str) -> Vec<i32> {
    text.split(|letter: char| !letter.is_ascii_digit() && letter != '-')
        .filter_map(|number| number.parse().ok())
        .collect()
}

fn bare(name: &str) -> &str {
    let name = name.strip_prefix("claude_ai_").unwrap_or(name);
    name.strip_prefix("plugin_")
        .map_or(name, |plugin| plugin.split('_').next().unwrap_or(plugin))
}

pub fn looks_like_ours(server: &str) -> bool {
    namesake(server)
        .or_else(|| namesake(bare(server)))
        .is_some()
}

pub fn server(name: &str) -> String {
    if looks_like_ours(name) && name != SERVER {
        return spelled_out(name);
    }
    let name = bare(name);
    if is_an_id(name) {
        return english(say::deeds::connector).to_owned();
    }
    let spelled = SPELLED.iter().find(|(raw, _)| *raw == name.to_lowercase());
    spelled.map_or_else(
        || capitalized(&spaced(name)),
        |(_, name)| (*name).to_owned(),
    )
}

pub fn act_of(server: &str, tool: &str) -> String {
    let words = lowered(&spaced(tool));
    let own = lowered(&spaced(server));
    let bare = words.strip_prefix(&own).map(str::trim);
    bare.filter(|bare| !bare.is_empty())
        .unwrap_or(&words)
        .to_owned()
}

pub(super) fn text<'a>(input: &'a Value, field: &str) -> Option<&'a str> {
    let text = input.get(field)?.as_str()?.trim();
    (!text.is_empty()).then_some(text)
}
