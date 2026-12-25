use super::call::Call;
use super::ground::Ground;
use super::step::steers;

const RUNS_ANOTHER: [&str; 24] = [
    "exec",
    "command",
    "cmd",
    "shell",
    "runner",
    "pager",
    "editor",
    "-pack",
    "plugin",
    "loader",
    "require",
    "preload",
    "wrapper",
    "template",
    "browser",
    "rsh",
    "eval",
    "setup",
    "transform",
    "preset",
    "resolver",
    "rulesdir",
    "parser",
    "interpreter",
];
const SAYS_HOW: [&str; 4] = ["config", "settings", "project", "manifest"];
const WRITES_INTO: [&str; 9] = [
    "out", "report", "junit", "target", "dest", "prefix", "log", "save", "coverage",
];
const HOLDS_HOOKS: [&str; 3] = [".git", ".husky", ".claude"];

fn name_of(flag: &str) -> &str {
    let name = flag.split_once('=').map_or(flag, |(name, _)| name);
    name.trim_start_matches('-')
}

fn is_about(name: &str, words: &[&str]) -> bool {
    let name = format!("-{}", name.to_lowercase());
    words.iter().any(|word| name.contains(word))
}

fn values<'a>(call: Call<'a>) -> impl Iterator<Item = (Option<&'a str>, &'a str)> {
    let mut before = None;
    call.words().filter_map(move |word| {
        let flag = before.replace(word).filter(|word| word.starts_with('-'));
        match word.split_once('=') {
            Some((name, value)) if name.starts_with('-') => Some((Some(name), value)),
            _ if word.starts_with('-') => None,
            _ => Some((flag.filter(|flag| !flag.contains('=')), word)),
        }
    })
}

fn is_written(flag: &str) -> bool {
    let name = name_of(flag);
    matches!(name, "o" | "t") || is_about(name, &WRITES_INTO)
}

pub(super) fn holds_hooks(path: &str) -> bool {
    path.split('/').any(|part| HOLDS_HOOKS.contains(&part))
}

pub(super) fn runs_another(call: Call<'_>, ground: &Ground) -> bool {
    let named = call
        .flags()
        .any(|flag| is_about(name_of(flag), &RUNS_ANOTHER));
    let how = values(call).any(|(flag, value)| {
        let says_how = flag.is_some_and(|flag| is_about(name_of(flag), &SAYS_HOW));
        let is_strange = value.contains('=') || value.starts_with('/') || ground.is_outside(value);
        says_how && is_strange && (value.contains('=') || !ground.holds_word(value))
    });
    named || how
}

pub(super) fn sets_a_program(word: &str) -> bool {
    let Some((name, value)) = word.split_once('=') else {
        return false;
    };
    let is_a_name = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    let is_plain = |letter: char| letter.is_ascii_alphanumeric() || "._-".contains(letter);
    let sets = !name.is_empty() && name.chars().all(is_a_name);
    sets && (steers(word) || !value.chars().all(is_plain))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reach {
    Stays,
    Writes,
    Unsaid,
}

pub(super) fn reach(call: Call<'_>, ground: &Ground) -> Reach {
    let mut reach = Reach::Stays;
    for (flag, value) in values(call) {
        let is_a_path = value.contains('/') || value.starts_with(['~', '$', '.']);
        if !is_a_path || value.contains("://") || !ground.is_outside(value) {
            continue;
        }
        if flag.is_some_and(is_written) {
            return Reach::Writes;
        }
        reach = Reach::Unsaid;
    }
    reach
}
