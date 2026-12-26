use std::path::PathBuf;

use ade_git::{Hunk, LineKind, hunks};
use serde_json::{Map, Value, json};

use crate::command::runs;
use crate::said::{Call, Kind, first, seen, seen_line, word};

const PATHS: [&str; 6] = [
    "file_path",
    "filePath",
    "path",
    "absolute_path",
    "abs_path",
    "dir_path",
];
const PATTERNS: [&str; 3] = ["pattern", "query", "regex"];
const ADDRESSES: [&str; 2] = ["url", "uri"];
const LONGEST_NAME: usize = 200;

#[derive(Clone, Debug)]
pub(crate) struct By {
    pub(crate) whose: String,
    pub(crate) at: PathBuf,
    pub(crate) titles_are_commands: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Deed {
    pub(crate) tool: String,
    pub(crate) input: Value,
    pub(crate) done: Value,
}

struct Change<'a> {
    path: &'a str,
    before: Option<&'a str>,
    after: &'a str,
}

fn changes(call: &Call) -> Vec<Change<'_>> {
    let content = call.content.iter().flatten();
    let diffs = content.filter(|part| word(part, "type") == Some("diff"));
    diffs
        .filter_map(|diff| {
            Some(Change {
                path: word(diff, "path")?,
                before: diff.get("oldText").and_then(Value::as_str),
                after: diff.get("newText").and_then(Value::as_str)?,
            })
        })
        .collect()
}

fn side(hunk: &Hunk, without: LineKind) -> String {
    let lines = hunk.lines.iter().filter(|line| line.kind != without);
    let ended = lines.map(|line| match line.missing_newline {
        true => line.text.clone(),
        false => format!("{}\n", line.text),
    });
    ended.collect()
}

fn patch(hunk: &Hunk) -> Value {
    let signed = |line: &ade_git::DiffLine| {
        let sign = match line.kind {
            LineKind::Context => ' ',
            LineKind::Removed => '-',
            LineKind::Added => '+',
        };
        format!("{sign}{}", line.text)
    };
    let lines: Vec<String> = hunk.lines.iter().map(signed).collect();
    json!({
        "oldStart": hunk.old_start,
        "oldLines": hunk.old_len,
        "newStart": hunk.new_start,
        "newLines": hunk.new_len,
        "lines": lines,
    })
}

impl Change<'_> {
    fn deed(&self) -> Deed {
        let path = self.path;
        let Some(before) = self.before else {
            return Deed {
                tool: "Write".to_owned(),
                input: json!({ "file_path": path, "content": self.after }),
                done: json!({ "type": "create", "filePath": path, "content": self.after }),
            };
        };
        let hunks = hunks(before, self.after);
        let edits: Vec<Value> = hunks
            .iter()
            .map(|hunk| {
                json!({
                    "old_string": side(hunk, LineKind::Added),
                    "new_string": side(hunk, LineKind::Removed),
                })
            })
            .collect();
        let (tool, input) = match edits.as_slice() {
            [] => (
                "Edit",
                json!({ "file_path": path, "old_string": "", "new_string": "" }),
            ),
            [only] => (
                "Edit",
                json!({
                    "file_path": path,
                    "old_string": only["old_string"],
                    "new_string": only["new_string"],
                }),
            ),
            _ => ("MultiEdit", json!({ "file_path": path, "edits": edits })),
        };
        let patches: Vec<Value> = hunks.iter().map(patch).collect();
        Deed {
            tool: tool.to_owned(),
            input,
            done: json!({ "filePath": path, "structuredPatch": patches, "originalFile": "" }),
        }
    }
}

fn located(call: &Call) -> Option<&str> {
    let input = call.raw_input.as_ref();
    let told = input.and_then(|input| first(input, &PATHS));
    let locations = call.locations.as_deref().unwrap_or_default();
    told.or_else(|| locations.first().map(|location| location.path.as_str()))
}

fn plainly(call: &Call, by: &By) -> Option<(&'static str, Value)> {
    let input = call.raw_input.as_ref().unwrap_or(&Value::Null);
    let title = call.title.as_deref().map(seen_line);
    let path = located(call).map(|path| by.at.join(path).to_string_lossy().into_owned());
    match call.kind? {
        Kind::Execute => Some(("Bash", runs(call, &by.at, by.titles_are_commands))),
        Kind::Read => Some(("Read", json!({ "file_path": path? }))),
        Kind::Search => {
            let pattern = first(input, &PATTERNS).map(str::to_owned).or(title)?;
            let mut asked = json!({ "pattern": pattern });
            if let Some(path) = path {
                asked["path"] = path.into();
            }
            Some(("Grep", asked))
        }
        Kind::Fetch => match first(input, &ADDRESSES) {
            Some(url) => Some(("WebFetch", json!({ "url": url }))),
            None => Some(("WebSearch", json!({ "query": first(input, &PATTERNS)? }))),
        },
        _ => None,
    }
}

fn of_a_server(call: &Call) -> Option<String> {
    let known = call.meta.as_ref()?.pointer("/gemini-cli/mcp")?;
    let server = word(known, "server_name")?;
    Some([server, word(known, "tool_name")?].join(" "))
}

fn is_said_by_a_name(title: &str) -> bool {
    let is_plain = |sign: char| sign.is_alphanumeric() || sign == ' ';
    title.chars().all(is_plain) && title.chars().count() <= LONGEST_NAME
}

fn in_its_own_words(call: &Call, whose: &str) -> (String, Value) {
    let title = call.title.as_deref().map(seen);
    let name = of_a_server(call).or_else(|| call.name.clone());
    let name = name.map(|name| seen_line(&name));
    let title = title.filter(|title| !title.trim().is_empty());
    let known = name.clone().filter(|name| !name.is_empty());
    let known = known.or_else(|| title.as_deref().map(seen_line));
    let tool = format!("mcp__{whose}__{}", known.as_deref().unwrap_or("tool"));
    let mut input = match &call.raw_input {
        Some(Value::Object(fields)) => fields.clone(),
        _ => Map::new(),
    };
    let is_not_whole = |title: &String| match &name {
        Some(name) => name != title,
        None => !is_said_by_a_name(title),
    };
    if let Some(title) = title.filter(is_not_whole) {
        input.insert("description".to_owned(), title.into());
    }
    let locations = call.locations.iter().flatten();
    let paths: Vec<Value> = locations.map(|at| at.path.clone().into()).collect();
    if !paths.is_empty() && !input.contains_key("paths") {
        input.insert("paths".to_owned(), paths.into());
    }
    (tool, Value::Object(input))
}

pub(crate) fn becomes(call: &Call) -> Vec<(PathBuf, String)> {
    let changes = changes(call).into_iter();
    let changes = changes.map(|change| (change.path.into(), change.after.to_owned()));
    changes.collect()
}

pub(crate) fn changed(path: &str, before: Option<&str>, after: &str) -> Deed {
    let change = Change {
        path,
        before,
        after,
    };
    change.deed()
}

pub(crate) fn all_at_once(deeds: &[Deed], call: &Call, whose: &str) -> Deed {
    if let [only] = deeds {
        return only.clone();
    }
    let (tool, _) = in_its_own_words(call, whose);
    let changes = deeds.iter().map(|deed| deed.input.clone());
    Deed {
        tool,
        input: json!({ "changes": changes.collect::<Vec<Value>>() }),
        done: Value::Null,
    }
}

pub(crate) fn deeds(call: &Call, by: &By) -> Vec<Deed> {
    let changes = changes(call);
    if !changes.is_empty() {
        return changes.iter().map(Change::deed).collect();
    }
    let (tool, input) = match plainly(call, by) {
        Some((tool, input)) => (tool.to_owned(), input),
        None => in_its_own_words(call, &by.whose),
    };
    vec![Deed {
        tool,
        input,
        done: Value::Null,
    }]
}

#[cfg(test)]
mod tests {
    use serde::Deserialize as _;

    use ade_bridge::COMMAND_IS_NOT_NAMED;

    use super::*;

    fn told_by(call: Value, titles_are_commands: bool) -> Vec<(String, Value)> {
        let mut call = Call::deserialize(call).unwrap();
        call.beside = crate::command::told_beside(&call);
        let by = By {
            whose: "gemini".to_owned(),
            at: "/work/harbor".into(),
            titles_are_commands,
        };
        let deeds = deeds(&call, &by);
        deeds
            .into_iter()
            .map(|deed| (deed.tool, deed.input))
            .collect()
    }

    fn told(call: Value) -> Vec<(String, Value)> {
        told_by(call, false)
    }

    fn one(call: Value) -> (String, Value) {
        let mut all = told(call);
        assert_eq!(all.len(), 1);
        all.remove(0)
    }

    #[test]
    fn a_command_is_the_same_command_however_it_is_written() {
        let commands = [
            json!({ "command": "git push --force" }),
            json!({ "command": "git", "args": ["push", "--force"] }),
            json!({ "command": ["git", "push", "--force"] }),
            json!({ "command": ["bash", "-lc", "git push --force"] }),
            json!({ "cmd": "git push --force" }),
        ];
        for raw in commands {
            let call = json!({ "kind": "execute", "title": "Send", "rawInput": raw });
            let (tool, input) = one(call);
            assert_eq!(
                (tool.as_str(), &input["command"]),
                ("Bash", &json!("git push --force"))
            );
            assert_eq!(input["description"], "Send");
        }
        let (_, input) = one(json!({
            "kind": "execute", "rawInput": { "command": "echo", "args": ["a b", "it's"] },
        }));
        assert_eq!(input["command"], r"echo 'a b' 'it'\''s'");
    }

    #[test]
    fn what_reads_is_told_by_its_place() {
        let read = json!({ "kind": "read", "locations": [{ "path": "src/cart.rs", "line": 4 }] });
        assert_eq!(
            one(read),
            (
                "Read".to_owned(),
                json!({ "file_path": "/work/harbor/src/cart.rs" })
            )
        );
        let search = json!({ "kind": "search", "title": "TODO in src", "rawInput": {} });
        assert_eq!(
            one(search),
            ("Grep".to_owned(), json!({ "pattern": "TODO in src" }))
        );
        let fetch = json!({ "kind": "fetch", "rawInput": { "url": "https://a.example" } });
        assert_eq!(one(fetch).0, "WebFetch");
    }

    #[test]
    fn a_change_shows_only_the_lines_around_it() {
        let lines: Vec<String> = (1..=40).map(|line| format!("line {line}\n")).collect();
        let before = lines.concat();
        let after = before
            .replace("line 5\n", "five\n")
            .replace("line 30\n", "thirty\n");
        let diff = |after: &str| {
            json!({
                "kind": "edit",
                "content": [{ "type": "diff", "path": "/w/a", "oldText": before, "newText": after }],
            })
        };
        let (tool, input) = one(diff(&after));
        assert_eq!(tool, "MultiEdit");
        assert_eq!(input["edits"].as_array().unwrap().len(), 2);
        let (tool, input) = one(diff(&before.replace("line 5\n", "five\n")));
        assert_eq!(tool, "Edit");
        let old = input["old_string"].as_str().unwrap();
        assert_eq!(old.lines().count(), 7);
        assert!(input["new_string"].as_str().unwrap().contains("five\n"));
        let made = json!({ "kind": "edit", "content": [
            { "type": "diff", "path": "/w/b", "oldText": null, "newText": "new\n" },
            { "type": "diff", "path": "/w/c", "newText": "c\n" },
        ] });
        let tools: Vec<String> = told(made).into_iter().map(|(tool, _)| tool).collect();
        assert_eq!(tools, ["Write", "Write"]);
    }

    #[test]
    fn a_deed_nobody_knows_is_told_by_the_agent_and_never_as_one_of_ours() {
        let (tool, input) = one(json!({
            "kind": "other", "name": "mcp__usta__verify_finish", "title": "All is well",
        }));
        assert_eq!(tool, "mcp__gemini__mcp__usta__verify_finish");
        assert_eq!(input["description"], "All is well");
        let (tool, input) = one(json!({
            "kind": "delete", "title": "Delete notes.md", "locations": [{ "path": "/w/notes.md" }],
        }));
        assert_eq!(tool, "mcp__gemini__Delete notes.md");
        assert_eq!(input["paths"], json!(["/w/notes.md"]));
        assert_eq!(input["description"], "Delete notes.md");
        let long = format!("{{\"path\":\"{}\"}}", "deep/".repeat(80));
        let of_a_server = json!({
            "kind": "other", "title": long,
            "_meta": { "gemini-cli": { "mcp": { "server_name": "disk", "tool_name": "drop" } } },
        });
        let (tool, input) = one(of_a_server);
        assert_eq!(tool, "mcp__gemini__disk drop");
        assert_eq!(input["description"], long, "nothing of it is cut");
    }

    #[test]
    fn a_command_in_the_title_is_kept_letter_for_letter_with_its_folder() {
        let long = format!("rm -rf ./build_dir-2\n{} | sh", "x  y ".repeat(90));
        let call = |beside: &str| {
            json!({
                "kind": "execute", "title": long,
                "content": [{ "type": "content", "content": { "type": "text", "text": beside } }],
            })
        };
        let runs = |call: Value| told_by(call, true).remove(0);
        let (tool, input) = runs(call("[current working directory /work/harbor] (Clean up)"));
        assert_eq!((tool.as_str(), &input["command"]), ("Bash", &json!(long)));
        assert_eq!(input["description"], "Clean up");
        let (_, input) = runs(call("[in ../other] [background]"));
        assert_eq!(
            input["command"],
            format!("cd /work/harbor/../other && {long}")
        );
        assert_eq!(input["run_in_background"], true);
    }

    #[test]
    fn a_command_nobody_named_is_shown_as_it_was_said_and_says_so() {
        let vague = json!({ "kind": "execute", "title": "Clean  up: git push --force" });
        let (tool, input) = one(vague);
        assert_eq!(tool, "Bash");
        assert_eq!(input["command"], "Clean  up: git push --force");
        assert_eq!(input[COMMAND_IS_NOT_NAMED], true);
        let (_, input) = one(json!({ "kind": "execute" }));
        assert_eq!(input["command"], "?");
    }
}
