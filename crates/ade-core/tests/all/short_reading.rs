use std::fs;
use std::path::{Path, PathBuf};

const PROGRESS: &str = "docs/PROGRESS.md";
const DESIGN: &str = "docs/DESIGN.md";
const HISTORY: &str = "docs/history";
const VERIFY: &str = ".claude/skills/verify-usta/SKILL.md";
const ONE_ORDER_AT_A_TIME: [&str; 2] = ["GPUI_KIT_DRIVER=socket:", "nc -U"];
const BESIDE_THE_DESIGN: &str = "docs/design";
const MOST_LINES: usize = 500;
const SHORT: [(&str, usize, &str); 2] = [
    (
        PROGRESS,
        64 * 1024,
        "what a release decided and measured goes into docs/history, see its README",
    ),
    (
        DESIGN,
        80 * 1024,
        "the rules of one surface go into docs/design, see Where the rest is",
    ),
];
const READ_BY_EVERY_AGENT: [&str; 5] = [
    "CLAUDE.md",
    "AGENTS.md",
    ".claude/rules",
    ".claude/skills",
    ".claude/agents",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn files_in(folder: &str) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(root().join(folder))
        .unwrap_or_else(|error| panic!("{folder}: {error}"))
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md") && name != "README.md")
        .collect();
    found.sort();
    found
}

fn texts_under(path: &Path, found: &mut Vec<PathBuf>) {
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            texts_under(&entry.unwrap().path(), found);
        }
    } else if path.extension().is_some_and(|kind| kind == "md") {
        found.push(path.to_owned());
    }
}

fn too_long(text: &str, most_bytes: usize) -> Option<String> {
    let lines = text.lines().count();
    if lines > MOST_LINES {
        return Some(format!("{lines} lines, {MOST_LINES} at most"));
    }
    let bytes = text.len();
    (bytes > most_bytes).then(|| format!("{bytes} bytes, {most_bytes} at most"))
}

fn without_a_row(table: &str, folder: &str, prefix: &str) -> Vec<String> {
    files_in(folder)
        .into_iter()
        .filter(|name| !table.contains(&format!("`{prefix}{name}`")))
        .collect()
}

fn rows_that_lead_nowhere(table: &str, folder: &str, prefix: &str) -> Vec<String> {
    let named = table.split('`').skip(1).step_by(2);
    named
        .filter_map(|name| name.strip_prefix(prefix))
        .filter(|name| name.ends_with(".md") && !name.contains('<') && !name.contains('/'))
        .filter(|name| !root().join(folder).join(name).is_file())
        .map(str::to_owned)
        .collect()
}

#[test]
fn what_a_session_reads_at_its_start_stays_short() {
    for (path, most_bytes, where_the_rest_goes) in SHORT {
        let found = too_long(&read(path), most_bytes);
        assert_eq!(found, None, "{path}: {where_the_rest_goes}");
    }
}

#[test]
fn a_text_that_grew_is_told_by_its_lines_and_by_its_weight() {
    let lines = "a rule\n".repeat(MOST_LINES + 1);
    assert_eq!(
        too_long(&lines, usize::MAX),
        Some("501 lines, 500 at most".to_owned())
    );
    let heavy = "a".repeat(2_000);
    assert_eq!(
        too_long(&heavy, 1_024),
        Some("2000 bytes, 1024 at most".to_owned())
    );
    assert_eq!(too_long(&heavy, 2_000), None);
}

#[test]
fn every_file_of_the_history_has_its_row_and_every_row_its_file() {
    let progress = read(PROGRESS);
    let (_, table) = progress
        .split_once("## Where the history is")
        .expect("no table of the history");
    assert_eq!(without_a_row(table, HISTORY, ""), [""; 0]);
    assert_eq!(rows_that_lead_nowhere(table, HISTORY, ""), [""; 0]);
    assert!(files_in(HISTORY).len() > 10);
}

#[test]
fn every_file_beside_the_design_has_its_row_and_every_row_its_file() {
    let design = read(DESIGN);
    let (_, after) = design
        .split_once("## Where the rest is")
        .expect("no table of what lies beside");
    let (table, _) = after.split_once("\n## ").expect("the table never ends");
    let prefix = format!("{BESIDE_THE_DESIGN}/");
    assert_eq!(without_a_row(table, BESIDE_THE_DESIGN, &prefix), [""; 0]);
    assert_eq!(
        rows_that_lead_nowhere(table, BESIDE_THE_DESIGN, &prefix),
        [""; 0]
    );
    assert!(files_in(BESIDE_THE_DESIGN).len() > 3);
}

#[test]
fn no_text_every_agent_reads_sends_it_into_a_file_of_the_history() {
    let mut texts = Vec::new();
    for place in READ_BY_EVERY_AGENT {
        texts_under(&root().join(place), &mut texts);
    }
    assert!(texts.len() > 10, "only {} texts", texts.len());
    let into_a_file = format!("{HISTORY}/");
    for text in texts {
        let said = fs::read_to_string(&text).unwrap();
        let named: Vec<&str> = said
            .split(&into_a_file)
            .skip(1)
            .map(|rest| rest.split(['`', ' ', ')', '\n']).next().unwrap_or(""))
            .filter(|name| name.ends_with(".md") && !name.contains('<') && *name != "README.md")
            .collect();
        assert_eq!(named, [""; 0], "{}", text.display());
    }
}

#[test]
fn how_to_send_one_order_to_a_driven_usta_stands_where_a_session_reads() {
    let read_at_work = [read(PROGRESS), read(VERIFY)];
    for needed in ONE_ORDER_AT_A_TIME {
        assert!(
            read_at_work.iter().any(|text| text.contains(needed)),
            "`{needed}` stands only in the history: say it in {PROGRESS} or in {VERIFY}"
        );
    }
}
