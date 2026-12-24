use std::fs;
use std::path::{Path, PathBuf};

const COLUMN: &str = "payload";
const READ_THROUGH: &str = "Details";
const WEIGH_ONLY: [&str; 2] = ["octet_length", "typeof"];
const LOOKED_AT: [&str; 2] = [
    "WHERE kind = 'command' AND (runs_git = 1 OR instr(payload, 'git ') > 0)",
    "DROP INDEX trace_events_git; CREATE INDEX trace_events_git",
];
const BEFORE_PACKING: &str = "CREATE INDEX trace_events_git ON trace_events (session_id, \
    started_at) WHERE kind = 'command' AND instr(payload, 'git ') > 0;";
const COMPARES: [&str; 14] = [
    "=", "<", ">", "!", "||", "->", "LIKE", "GLOB", "REGEXP", "MATCH", "IS ", "IN ", "BETWEEN",
    "COLLATE",
];

fn is_of_a_name(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

fn literals(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<String> = None;
    let mut letters = source.chars().peekable();
    let mut before = ' ';
    while let Some(letter) = letters.next() {
        match (&mut open, letter) {
            (Some(words), '\\') => match letters.next() {
                Some('\n') => while letters.next_if(|it| it.is_whitespace()).is_some() {},
                Some(escaped) => words.push(escaped),
                None => {}
            },
            (Some(_), '"') => found.extend(open.take()),
            (Some(words), letter) => words.push(letter),
            (None, '"') if before != '\'' => open = Some(String::new()),
            (None, _) => {}
        }
        before = letter;
    }
    let on_one_line = |it: String| it.split_whitespace().collect::<Vec<_>>().join(" ");
    found.into_iter().map(on_one_line).collect()
}

fn function_around(before: &str) -> Option<&str> {
    let mut depth = 0;
    let opens = before.char_indices().rev().find(|(_, letter)| {
        depth += match letter {
            ')' => 1,
            '(' => -1,
            _ => 0,
        };
        depth < 0
    });
    let before = &before[..opens?.0];
    let name = before.rsplit(|letter| !is_of_a_name(letter)).next();
    name.filter(|name| !name.is_empty())
}

fn looks_inside(before: &str, after: &str) -> bool {
    let bare = before.trim_end_matches(is_of_a_name);
    let (before, table) = match before.strip_suffix('.') {
        Some(named) => {
            let start = named.trim_end_matches(is_of_a_name);
            (start, &named[start.len()..])
        }
        None => (bare, ""),
    };
    let (before, after) = (before.trim_end(), after.trim_start());
    if table == "excluded" {
        return !before.ends_with("payload =");
    }
    if !table.is_empty() && ["new", "old"].contains(&table.to_lowercase().as_str()) {
        return true;
    }
    if let Some(function) = function_around(before) {
        return !WEIGH_ONLY.contains(&function);
    }
    if let Some(value) = after.strip_prefix('=') {
        let is_set = before.rfind("SET") > before.rfind("WHERE");
        let value = value.trim_start();
        return !is_set || !(value.starts_with('?') || value.starts_with("excluded."));
    }
    COMPARES.iter().any(|sign| after.starts_with(sign))
        || COMPARES
            .iter()
            .any(|sign| before.ends_with(sign.trim_end()))
}

fn faults(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for sql in literals(source) {
        let mut rest = sql.replace(BEFORE_PACKING, "");
        for known in LOOKED_AT {
            rest = rest.replace(known, "");
        }
        if rest.contains("trace_events") && rest.contains("SELECT *") {
            found.push(format!("every column is named: {sql}"));
        }
        for (at, _) in rest.match_indices(COLUMN) {
            let (before, after) = (&rest[..at], &rest[at + COLUMN.len()..]);
            if before.ends_with(is_of_a_name) || after.starts_with(is_of_a_name) {
                continue;
            }
            if looks_inside(before, after) {
                found.push(format!("SQL looks into what may be packed: {sql}"));
            }
            let is_written = before.contains("INSERT INTO trace_events (");
            let is_read = before.contains("SELECT") || before.starts_with("id, session_id");
            let is_read = is_read && !is_written;
            if is_read && !source.contains(READ_THROUGH) {
                found.push(format!("details are read through Details: {sql}"));
            }
        }
    }
    found
}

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

#[test]
fn no_sql_looks_into_details_that_may_be_packed() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for of in fs::read_dir(crates).unwrap() {
        sources(&of.unwrap().path().join("src"), &mut files);
    }
    let mut looked_at = 0;
    for file in files {
        let source = fs::read_to_string(&file).unwrap();
        if source.contains("rusqlite") || source.contains("trace_events") {
            looked_at += usize::from(source.contains(COLUMN));
            assert_eq!(faults(&source), Vec::<String>::new(), "{}", file.display());
        }
    }
    assert!(looked_at > 4, "{looked_at}");
}

#[test]
fn sql_that_looks_into_details_is_seen() {
    for sql in [
        "UPDATE trace_events SET payload = json_set(payload, '$.answer', 'skipped')",
        "SELECT id FROM trace_events WHERE json_extract(payload, '$.decision') IS NULL",
        "SELECT id FROM trace_events AS e WHERE json_extract(e.payload, '$.tool') = 'Bash'",
        "SELECT json_patch('{}', payload) FROM trace_events",
        "SELECT id FROM trace_events WHERE payload LIKE '%shop%'",
        "SELECT id FROM trace_events WHERE payload = ?1",
        "SELECT id FROM trace_events WHERE ?1 = payload",
        "SELECT payload ->> '$.tool' FROM trace_events",
        "SELECT id FROM trace_events WHERE instr(payload, 'git ') > 0",
        "CREATE TRIGGER told AFTER INSERT ON trace_events BEGIN INSERT INTO words VALUES \
         (NEW.payload); END;",
        "SELECT id, payload FROM trace_events",
        "SELECT * FROM trace_events",
    ] {
        assert!(!faults(&format!("ask(\"{sql}\")")).is_empty(), "{sql}");
    }
    for sql in [
        "INSERT INTO trace_events (id, payload) VALUES (?1, ?2)",
        "UPDATE trace_events SET payload = ?2, runs_git = ?3 WHERE id = ?1",
        "UPDATE trace_events SET runs_git = 1, payload = excluded.payload",
        "SELECT SUM(octet_length(payload)) FROM trace_events",
        "WITH n AS (SELECT 1) INSERT INTO trace_events (id, payload) SELECT 'a', '{}' FROM n",
    ] {
        let source = format!("fn read() -> Details {{ ask(\"{sql}\") }}");
        assert_eq!(faults(&source), Vec::<String>::new(), "{sql}");
    }
}
