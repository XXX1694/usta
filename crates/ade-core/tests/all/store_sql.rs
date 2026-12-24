use std::fs;
use std::path::{Path, PathBuf};

const COLUMN: &str = "payload";
const HOME: [&str; 3] = [
    "store/details.rs",
    "store/details/row.rs",
    "store/migrations.rs",
];
const WEIGH_ONLY: [&str; 2] = ["octet_length", "typeof"];
const LOOKED_AT: &str = "WHERE kind = 'command' AND (runs_git = 1 OR instr(payload, 'git ') > 0)";
const BEFORE_PACKING: &str = "CREATE INDEX trace_events_git ON trace_events (session_id, \
    started_at) WHERE kind = 'command' AND instr(payload, 'git ') > 0;";
const COMPARES: [&str; 17] = [
    "=", "<", ">", "!", "||", "->", "like", "glob", "regexp", "match", "is ", "in ", "between",
    "collate", "as ", "by", "distinct",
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
    if !table.is_empty() && ["new", "old"].contains(&table) {
        return true;
    }
    if let Some(function) = function_around(before) {
        return !WEIGH_ONLY.contains(&function);
    }
    if let Some(value) = after.strip_prefix('=') {
        let is_set = before.rfind("set") > before.rfind("where");
        let value = value.trim_start();
        return !is_set || !(value.starts_with('?') || value.starts_with("excluded."));
    }
    COMPARES.iter().any(|sign| after.starts_with(sign))
        || COMPARES
            .iter()
            .any(|sign| before.ends_with(sign.trim_end()))
}

fn names_the_column(sql: &str) -> impl Iterator<Item = (&str, &str)> {
    let found = sql.match_indices(COLUMN);
    let parts = found.map(|(at, _)| (&sql[..at], &sql[at + COLUMN.len()..]));
    parts.filter(|(before, after)| {
        !before.ends_with(is_of_a_name) && !after.starts_with(is_of_a_name)
    })
}

fn faults(source: &str, is_home: bool) -> Vec<String> {
    let mut found = Vec::new();
    if source.contains("concat!") {
        found.push("SQL is written in one piece".to_owned());
    }
    for sql in literals(source) {
        let rest = sql.replace(BEFORE_PACKING, "").replace(LOOKED_AT, "");
        let rest = rest.to_lowercase();
        let columns = rest.replace("count(*)", "");
        if columns.contains("select") && columns.contains('*') {
            found.push(format!("every column is named: {sql}"));
        }
        if !is_home && names_the_column(&rest).next().is_some() {
            found.push(format!("the column is known to store/details only: {sql}"));
        }
        if is_home && names_the_column(&rest).any(|(before, after)| looks_inside(before, after)) {
            found.push(format!("SQL looks into what may be packed: {sql}"));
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
    let mut homes = 0;
    for file in files {
        let name = file.to_string_lossy().into_owned();
        let source = fs::read_to_string(&file).unwrap();
        let asks = name.contains("ade-core/src/store")
            || source.contains("rusqlite")
            || source.contains("trace_events");
        if !asks || name.ends_with("/tests.rs") || name.contains("/tests/") {
            continue;
        }
        let is_home = HOME.iter().any(|home| name.ends_with(home));
        homes += usize::from(is_home);
        assert_eq!(faults(&source, is_home), Vec::<String>::new(), "{name}");
    }
    assert_eq!(homes, HOME.len());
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
        "SELECT * FROM trace_events",
        "SELECT e.* FROM trace_events AS e",
        "SELECT id, * FROM trace_events",
        "SELECT ID FROM TRACE_EVENTS WHERE JSON_EXTRACT(PAYLOAD, '$.tool') = 'Bash'",
        "SELECT id FROM trace_events WHERE Payload LIKE '%shop%'",
        "SELECT payload AS p FROM trace_events",
        "SELECT DISTINCT payload FROM trace_events",
        "SELECT id FROM trace_events ORDER BY payload",
    ] {
        let source = format!("ask(\"{sql}\")");
        assert!(!faults(&source, true).is_empty(), "at home: {sql}");
        assert!(!faults(&source, false).is_empty(), "elsewhere: {sql}");
    }
    for source in [
        "ask(\"SELECT id, payload FROM trace_events\")",
        "ask(\"INSERT INTO trace_events (id, PAYLOAD) VALUES (?1, ?2)\")",
        "const COLUMN: &str = \"payload\";",
        "ask(concat!(\"SELECT pay\", \"load FROM trace_events\"))",
    ] {
        assert!(!faults(source, false).is_empty(), "elsewhere: {source}");
    }
    for sql in [
        "SELECT id, payload FROM trace_events",
        "INSERT INTO trace_events (id, payload) VALUES (?1, ?2)",
        "UPDATE trace_events SET payload = ?2, runs_git = ?3 WHERE id = ?1",
        "UPDATE trace_events SET runs_git = 1, payload = excluded.payload",
        "SELECT SUM(octet_length(payload)), COUNT(*) FROM trace_events",
    ] {
        let source = format!("ask(\"{sql}\")");
        assert_eq!(faults(&source, true), Vec::<String>::new(), "{sql}");
    }
    let elsewhere = "ask(\"SELECT started_at, id, COUNT(*) FROM trace_events\")";
    assert_eq!(faults(elsewhere, false), Vec::<String>::new());
}
