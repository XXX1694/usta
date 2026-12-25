use std::path::Path;

use ade_git::{Hunk, LineKind, hunks};
use serde_json::{Map, Value, json};

use crate::place::told_by;
use crate::said::{Call, Kind, seen_line, word};

const COMMANDS: [&str; 4] = ["command", "cmd", "script", "commandLine"];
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

fn first<'a>(input: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| word(input, key))
}

pub(crate) fn quoted(part: &str) -> String {
    let is_simple = |byte: u8| byte.is_ascii_alphanumeric() || b"_-./=:,+@%".contains(&byte);
    match !part.is_empty() && part.bytes().all(is_simple) {
        true => part.to_owned(),
        false => format!("'{}'", part.replace('\'', r"'\''")),
    }
}

pub(crate) fn command_line(program: &str, args: &[&str]) -> String {
    let args = args.iter().map(|arg| quoted(arg));
    let words: Vec<String> = std::iter::once(program.to_owned()).chain(args).collect();
    words.join(" ")
}

fn words(input: &Value, key: &str) -> Vec<String> {
    let listed = input.get(key).and_then(Value::as_array);
    let words = listed.into_iter().flatten().filter_map(Value::as_str);
    words.map(str::to_owned).collect()
}

fn command_in(input: &Value) -> Option<String> {
    let args = words(input, "args");
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if let Some(command) = first(input, &COMMANDS) {
        return Some(command_line(command, &args));
    }
    let whole = words(input, "command");
    let whole: Vec<&str> = whole.iter().map(String::as_str).collect();
    match whole.as_slice() {
        [] => None,
        [_, "-c" | "-lc", script] => Some((*script).to_owned()),
        [program, args @ ..] => Some(command_line(&quoted(program), args)),
    }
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

fn plainly(call: &Call, at: &Path) -> Option<(&'static str, Value)> {
    let input = call.raw_input.as_ref().unwrap_or(&Value::Null);
    let title = call.title.as_deref().map(seen_line);
    let path = located(call).map(|path| at.join(path).to_string_lossy().into_owned());
    match call.kind? {
        Kind::Execute => {
            let command = told_by(&command_in(input)?, at, input);
            let told = first(input, &["description"]).map(seen_line).or(title);
            let told = told.filter(|told| !command.contains(told.as_str()));
            let mut input = json!({ "command": command });
            if let Some(told) = told {
                input["description"] = told.into();
            }
            Some(("Bash", input))
        }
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

fn in_its_own_words(call: &Call, whose: &str) -> (String, Value) {
    let title = call.title.as_deref().map(seen_line);
    let name = call.name.as_deref().map(seen_line);
    let known = [&name, &title];
    let known = known.into_iter().flatten().find(|name| !name.is_empty());
    let tool = format!("mcp__{whose}__{}", known.map_or("tool", String::as_str));
    let mut input = match &call.raw_input {
        Some(Value::Object(fields)) => fields.clone(),
        _ => Map::new(),
    };
    if let Some(title) = title.filter(|title| Some(title) != name.as_ref() && name.is_some()) {
        input.insert("description".to_owned(), title.into());
    }
    let locations = call.locations.iter().flatten();
    let paths: Vec<Value> = locations.map(|at| at.path.clone().into()).collect();
    if !paths.is_empty() && !input.contains_key("paths") {
        input.insert("paths".to_owned(), paths.into());
    }
    (tool, Value::Object(input))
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

pub(crate) fn deeds(call: &Call, whose: &str, at: &Path) -> Vec<Deed> {
    let changes = changes(call);
    if !changes.is_empty() {
        return changes.iter().map(Change::deed).collect();
    }
    let (tool, input) = match plainly(call, at) {
        Some((tool, input)) => (tool.to_owned(), input),
        None => in_its_own_words(call, whose),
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

    use super::*;

    fn told(call: Value) -> Vec<(String, Value)> {
        let call = Call::deserialize(call).unwrap();
        let deeds = deeds(&call, "gemini", Path::new("/work/harbor"));
        deeds
            .into_iter()
            .map(|deed| (deed.tool, deed.input))
            .collect()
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
        let (tool, _) = one(json!({ "kind": "execute", "title": "Update files" }));
        assert_eq!(
            tool, "mcp__gemini__Update files",
            "it did not say the command"
        );
    }
}
