use std::fs;
use std::path::{Path, PathBuf};

const MACROS: [&str; 6] = ["trace", "debug", "info", "warn", "error", "event"];
const REACH_THE_LOG: [&str; 3] = ["info", "warn", "error"];
const THE_JOURNAL_ITSELF: &str = "ade-core/src/journal/";
const HIDDEN_OR_COUNTED: [&str; 30] = [
    "avd", "browser", "bytes", "count", "events", "failed", "file", "folder", "given", "left",
    "lost", "missed", "name", "number", "owner", "path", "project", "root", "run", "saved",
    "serial", "session", "size", "skipped", "slot", "total", "tries", "udid", "url", "wanted",
];
const WRITTEN_AS_THEY_ARE: [&str; 15] = [
    "also", "build", "ended", "error", "fault", "part", "pause", "platform", "problem", "reason",
    "refused", "scene", "since", "until", "why",
];
const WRITTEN_FROM: [&str; 9] = [
    "kind = %error.in_short()",
    "kind = ?error.kind()",
    "kind = ?shut.trouble",
    "kind = ?trouble",
    "kind = fault.kind()",
    "setting = before.setting",
    "setting = debt.setting",
    "tool = %call.tool",
    "why = %shut",
];
const BESIDE_GIT: [&str; 20] = [
    "a folder was not added",
    "which bases a worktree gets is not known",
    "a kept rule could not be remembered",
    "the config is not known as written by Usta",
    "nobody can follow the pull requests",
    "the host cannot leave a sign of its life",
    "the queue is not written down",
    "the text of an issue nobody took stays",
    "the issues of sessions could not be read",
    "a text for an agent was not written",
    "a proof does not remember that something changed since",
    "the proof of a task could not be written",
    "who made the commits is not known",
    "who made the commit is not kept",
    "older sessions still name the old folder",
    "Claude Code hooks were not removed from an unused worktree",
    "Claude Code hooks were not installed in the worktree",
    "the ports of the worktrees were not read",
    "the worktree got no port",
    "the ports of removed worktrees were not freed",
];
const TOLD_IN_WORDS: [&str; 5] = [
    r#"begin(&folder, &format!("Usta {} starts", env!("CARGO_PKG_VERSION")))"#,
    r#"begin(folder, &format!("The host of Usta {} starts", env!("CARGO_PKG_VERSION")))"#,
    r#"end(&format!("Usta did not start: {}", noted(&format!("{error:#}"))))"#,
    r#"tell("Usta quits")"#,
    "tell(&versions.line())",
];
const OF_THE_JOURNAL: [&str; 6] = ["Pen", "FILE", "begin(", "end(", "tell(", "folder("];

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).into_iter().flatten() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ending| ending == "rs") {
            found.push(path);
        }
    }
}

fn arguments(inside: &str) -> Vec<String> {
    let mut found = vec![String::new()];
    let (mut depth, mut in_words, mut before) = (0, false, ' ');
    for letter in inside.chars() {
        match letter {
            '"' if before != '\\' => in_words = !in_words,
            '(' | '[' | '{' if !in_words => depth += 1,
            ')' | ']' | '}' if !in_words && depth == 0 => break,
            ')' | ']' | '}' if !in_words => depth -= 1,
            _ => {}
        }
        before = letter;
        match letter {
            ',' if !in_words && depth == 0 => found.push(String::new()),
            _ => found.last_mut().unwrap().push(letter),
        }
    }
    let on_one_line = |it: &String| it.split_whitespace().collect::<Vec<_>>().join(" ");
    let found = found.iter().map(on_one_line);
    found.filter(|argument| !argument.is_empty()).collect()
}

fn only_constants_in(message: &str) -> bool {
    let is_loud = |letter: char| letter.is_ascii_uppercase() || letter == '_';
    message.split('{').skip(1).all(|rest| {
        let name = rest.split('}').next().unwrap_or_default();
        !name.is_empty() && name.chars().all(is_loud)
    })
}

fn may_be_handed_over(field: &str) -> bool {
    let Some((name, value)) = field.split_once(" = ") else {
        let name = field.trim_start_matches(['%', '?']);
        return HIDDEN_OR_COUNTED.contains(&name) || WRITTEN_AS_THEY_ARE.contains(&name);
    };
    HIDDEN_OR_COUNTED.contains(&name) || value.starts_with('"') || WRITTEN_FROM.contains(&field)
}

fn fault_of_a_call(source: &str, inside: &str) -> Option<&'static str> {
    let mut fields = arguments(inside);
    let message = fields.pop().unwrap_or_default();
    if !message.starts_with('"') || !message.ends_with('"') || !only_constants_in(&message) {
        return Some("the last word is not a fixed sentence");
    }
    if !fields.iter().all(|field| may_be_handed_over(field)) {
        return Some("nobody looked at what is in a field");
    }
    let is_whole = fields.iter().any(|field| field.ends_with("error"));
    let is_near_git = source.contains("GitError") || source.contains("ade_git");
    let is_known = BESIDE_GIT.contains(&message.trim_matches('"'));
    (is_whole && is_near_git && !is_known).then_some("a fault of git goes in short")
}

fn faults(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut tell = |fault: &str, at: usize| {
        let line = source[at..].lines().next().unwrap_or_default();
        found.push(format!("{fault}: {line}"));
    };
    for (at, whole) in source.match_indices("use tracing") {
        if !source[at + whole.len()..].starts_with('_') {
            tell("a macro is called by its whole name", at);
        }
    }
    for name in MACROS {
        for (at, whole) in source.match_indices(&format!("{name}!")) {
            let before = &source[..at];
            if before.ends_with(|letter: char| letter.is_alphanumeric() || letter == '_') {
                continue;
            }
            let after = &source[at + whole.len()..];
            if name == "event" || !before.ends_with("tracing::") || !after.starts_with('(') {
                tell("the journal is called in one way only", at);
            } else if REACH_THE_LOG.contains(&name)
                && let Some(fault) = fault_of_a_call(source, &after[1..])
            {
                tell(fault, at);
            }
        }
    }
    for (at, whole) in source.match_indices("journal::") {
        let after = &source[at + whole.len()..];
        if !OF_THE_JOURNAL.iter().any(|known| after.starts_with(known)) {
            tell("the journal is called by its whole name", at);
        }
        for name in ["begin(", "end(", "tell("] {
            let words = after.strip_prefix(name).map(arguments);
            let call = words.map(|words| format!("{name}{})", words.join(", ")));
            let is_known = |call: &String| {
                let tight = call.replace("( ", "(").replace(" )", ")");
                TOLD_IN_WORDS.contains(&tight.as_str())
            };
            if call.is_some_and(|call| !is_known(&call)) {
                tell("words nobody looked at", at);
            }
        }
    }
    found
}

#[test]
fn no_call_hands_free_text_to_the_journal() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for of in fs::read_dir(crates).unwrap() {
        sources(&of.unwrap().path().join("src"), &mut files);
    }
    let mut calls = 0;
    let mut told = Vec::new();
    for file in files {
        if file.to_string_lossy().contains(THE_JOURNAL_ITSELF) {
            continue;
        }
        let source = fs::read_to_string(&file).unwrap();
        calls += source.matches("tracing::").count();
        let of_this = faults(&source).into_iter();
        told.extend(of_this.map(|fault| format!("{}: {fault}", file.display())));
    }
    assert!(told.is_empty(), "{told:#?}");
    assert!(calls > 90, "{calls}");
}

#[test]
fn a_call_that_goes_round_the_rule_is_seen() {
    for call in [
        r#"tracing::warn!("{title}");"#,
        r#"tracing::warn!("{}", title);"#,
        r#"tracing::warn!(?title, "a title");"#,
        r#"tracing::warn!(error = %session.prompt, "a prompt");"#,
        r#"tracing::warn!(target: "ade", "a target");"#,
        r#"use tracing::warn;"#,
        r#"use tracing::{info, warn};"#,
        r#"use tracing as told;"#,
        r#"warn!("{title}");"#,
        r#"log::warn!("{title}");"#,
        r#"tracing::event!(tracing::Level::WARN, "{title}");"#,
        r#"tracing::warn!{"{title}"}"#,
        r#"tracing::warn!(kind = %branch, "a branch");"#,
        r#"tracing::warn!(%kind, "a branch");"#,
        r#"tracing::warn!(why = %branch, "a branch");"#,
        r#"tracing::warn!(kind = "Fixed", "{title}");"#,
        r#"ade_git::status(root).map_err(|error| tracing::warn!(%error, "no status"));"#,
        r#"journal::tell(&title);"#,
        r#"journal::end(&format!("Usta did not start: {error}"));"#,
        r#"use ade_core::journal::{tell};"#,
        r#"use ade_core::journal::tell;"#,
    ] {
        assert!(!faults(call).is_empty(), "{call}");
    }
    for call in [
        r#"tracing::warn!(%error, root = %root.display(), "a folder, (not) there");"#,
        r#"tracing::warn!(kind = %error.in_short(), "ade_git failed");"#,
        r#"tracing::debug!(%title, "debug does not reach the log");"#,
        r#"journal::tell("Usta quits");"#,
        r#"eprintln!("{title}");"#,
        r#"use tracing_subscriber::filter::LevelFilter;"#,
    ] {
        assert_eq!(faults(call), Vec::<String>::new(), "{call}");
    }
}
