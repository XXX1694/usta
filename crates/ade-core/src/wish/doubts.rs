use super::call::Call;
use super::files;
use super::ground::Ground;
use super::step::steers;

const RUNS_ANOTHER: [&str; 25] = [
    "program",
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
const CONFIGURED_BY_C: [&str; 10] = [
    "eslint",
    "prettier",
    "pytest",
    "jest",
    "vitest",
    "mocha",
    "ruff",
    "stylelint",
    "playwright",
    "vite",
];
const SECRET: [&str; 6] = ["key", "token", "secret", "pass", "auth", "cred"];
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

pub(super) fn where_it_runs_by_itself(path: &str) -> Option<usize> {
    const PLACES: [&str; 6] = [
        ".husky/",
        ".git/hooks/",
        ".git/config",
        ".claude/hooks/",
        ".claude/settings.json",
        ".claude/settings.local.json",
    ];
    PLACES.iter().find_map(|place| {
        let at = path.rfind(place)?;
        let begins_a_part = at == 0 || path[..at].ends_with('/');
        let ends_it = place.ends_with('/') || at + place.len() == path.len();
        (begins_a_part && ends_it).then_some(at)
    })
}

pub(super) fn runs_another(call: Call<'_>, ground: &Ground) -> bool {
    let named = call
        .flags()
        .any(|flag| is_about(name_of(flag), &RUNS_ANOTHER));
    let by_c = CONFIGURED_BY_C.contains(&call.program);
    let how = values(call).any(|(flag, value)| {
        let says_how = flag
            .is_some_and(|flag| is_about(name_of(flag), &SAYS_HOW) || by_c && name_of(flag) == "c");
        let is_strange = value.contains('=') || value.starts_with('/') || ground.is_outside(value);
        says_how && is_strange && (value.contains('=') || !ground.holds_word(value))
    });
    named || how
}

fn is_in_the_path_of_an_address(word: &str) -> bool {
    let Some((_, address)) = word.split_once("://") else {
        return false;
    };
    let (host, path) = address.split_once('/').unwrap_or((address, ""));
    let (path, asked) = path.split_once('?').unwrap_or((path, ""));
    let path = path.to_lowercase();
    let is_secret = path
        .split('$')
        .skip(1)
        .any(|name| SECRET.iter().any(|word| name.contains(word)));
    !host.contains('$') && !asked.contains('$') && !is_secret
}

pub(super) fn tells_a_variable(call: Call<'_>) -> bool {
    let saved = files::saved_as(call);
    let mut open = call.words().filter(|word| word.contains('$'));
    open.any(|word| Some(word) != saved && !is_in_the_path_of_an_address(word))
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
