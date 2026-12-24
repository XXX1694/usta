use std::fs;
use std::path::{Path, PathBuf};

const KNOWN: [&str; 45] = [
    "error", "why", "fault", "problem", "also", "reason", "refused", "ended", "kind", "setting",
    "what", "scene", "tool", "platform", "browser", "root", "path", "folder", "slot", "file",
    "url", "name", "serial", "udid", "avd", "run", "session", "project", "owner", "skipped",
    "total", "lost", "left", "number", "failed", "wanted", "given", "events", "saved", "missed",
    "tries", "count", "bytes", "code", "size",
];
const FREE_TEXT: [&str; 8] = [
    "title", "prompt", ".text", "summary", "body", "words", "message", "said",
];
const NOT_OF_GIT: [&str; 1] = ["Claude Code hooks were not installed in the worktree"];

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

fn calls(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for level in ["info", "warn", "error"] {
        let opens = format!("tracing::{level}!(");
        for (at, _) in source.match_indices(&opens) {
            let inside = &source[at + opens.len()..];
            let (mut depth, mut in_words, mut before) = (1, false, ' ');
            let end = inside.find(|letter: char| {
                match letter {
                    '"' if before != '\\' => in_words = !in_words,
                    '(' if !in_words => depth += 1,
                    ')' if !in_words => depth -= 1,
                    _ => {}
                }
                before = letter;
                depth == 0
            });
            let call = &inside[..end.expect("the call ends")];
            found.push(call.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    found
}

fn fields(call: &str) -> (Vec<&str>, &str) {
    let (fields, message) = call.split_once('"').unwrap_or((call, ""));
    let fields = fields.split(", ").map(str::trim);
    (
        fields.filter(|field| !field.is_empty()).collect(),
        message.split_once('"').map_or(message, |found| found.0),
    )
}

fn only_constants_in(message: &str) -> bool {
    let is_loud = |letter: char| letter.is_ascii_uppercase() || letter == '_';
    let mut filled = message.split('{').skip(1);
    filled.all(|rest| {
        let name = rest.split('}').next().unwrap_or_default();
        !name.is_empty() && name.chars().all(is_loud)
    })
}

#[test]
fn no_call_hands_free_text_to_the_journal() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for of in fs::read_dir(crates).unwrap() {
        sources(&of.unwrap().path().join("src"), &mut files);
    }
    let mut looked_at = 0;
    for file in files {
        let source = fs::read_to_string(&file).unwrap();
        for call in calls(&source) {
            let (fields, message) = fields(&call);
            let at = format!("{}: {call}", file.display());
            looked_at += 1;
            assert!(only_constants_in(message), "the words are fixed: {at}");
            for field in fields {
                let (name, value) = field.split_once('=').unwrap_or((field, field));
                let name = name.trim().trim_start_matches(['%', '?']);
                assert!(KNOWN.contains(&name), "what is in \"{name}\"? {at}");
                let is_free = FREE_TEXT.iter().any(|free| value.contains(free));
                assert!(!is_free, "somebody's own words: {at}");
                let is_whole = name == "error" && source.contains("GitError");
                let is_known = NOT_OF_GIT.contains(&message);
                assert!(!is_whole || is_known, "a fault of git goes in short: {at}");
            }
        }
    }
    assert!(looked_at > 90, "{looked_at}");
}
