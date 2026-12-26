use std::path::Path;

use ade_bridge::{COMMAND_IS_NOT_NAMED, quoted, told_by, told_whole};
use serde_json::{Value, json};

use crate::said::{Call, first, seen_line, word};

const COMMANDS: [&str; 4] = ["command", "cmd", "script", "commandLine"];
const HERE: &str = "[current working directory ";
const THERE: &str = "[in ";
const ASIDE: &str = " [background]";
const NOTHING_SAID: &str = "?";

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

#[derive(Debug, PartialEq, Eq)]
struct Around<'a> {
    folder: &'a str,
    why: Option<&'a str>,
    is_aside: bool,
}

fn around(told: &str) -> Option<Around<'_>> {
    let (told, is_aside) = match told.strip_suffix(ASIDE) {
        Some(told) => (told, true),
        None => (told, false),
    };
    let inside = told
        .strip_prefix(HERE)
        .or_else(|| told.strip_prefix(THERE))?;
    let why_after = |at: usize| {
        let rest = &inside[at + 1..];
        let why = rest.strip_prefix(" (").and_then(|it| it.strip_suffix(')'));
        (rest.is_empty() || why.is_some()).then_some((at, why))
    };
    let ends = inside.match_indices(']').map(|(at, _)| at);
    let (at, why) = ends.filter_map(why_after).next_back()?;
    Some(Around {
        folder: &inside[..at],
        why,
        is_aside,
    })
}

pub(crate) fn told_beside(call: &Call) -> Option<String> {
    let parts = call.content.iter().flatten();
    let mut texts = parts.filter_map(|part| word(part.get("content")?, "text"));
    let told = texts.find(|text| around(text).is_some())?;
    Some(told.to_owned())
}

fn described(command: String, told: Option<&str>) -> Value {
    let told = told.map(seen_line);
    let told = told.filter(|told| !told.is_empty() && !command.contains(told.as_str()));
    let mut input = json!({ "command": command });
    if let Some(told) = told {
        input["description"] = told.into();
    }
    input
}

fn in_the_title(command: &str, call: &Call, at: &Path) -> Value {
    let around = call.beside.as_deref().and_then(around);
    let folder = around.as_ref().map(|around| Path::new(around.folder));
    let command = told_whole(command, at, folder, std::iter::empty());
    let mut input = described(command, around.as_ref().and_then(|around| around.why));
    if around.is_some_and(|around| around.is_aside) {
        input["run_in_background"] = true.into();
    }
    input
}

pub(crate) fn runs(call: &Call, at: &Path, titles_are_commands: bool) -> Value {
    let input = call.raw_input.as_ref().unwrap_or(&Value::Null);
    let title = call.title.as_deref();
    let title = title.filter(|title| !title.trim().is_empty());
    if let Some(command) = command_in(input) {
        let told = first(input, &["description"]).or(title);
        return described(told_by(&command, at, input), told);
    }
    match title {
        Some(command) if titles_are_commands => in_the_title(command, call, at),
        _ => {
            let told = title.or(call.name.as_deref()).unwrap_or(NOTHING_SAID);
            json!({ "command": told, COMMAND_IS_NOT_NAMED: true })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str) -> Option<(&str, Option<&str>, bool)> {
        around(text).map(|around| (around.folder, around.why, around.is_aside))
    }

    #[test]
    fn a_folder_and_a_reason_are_read_as_gemini_writes_them() {
        for (text, known) in [
            ("[in src]", ("src", None, false)),
            ("[in src] (Build it)", ("src", Some("Build it"), false)),
            ("[in src] [background]", ("src", None, true)),
            (
                "[current working directory /work/harbor] (fix a[0]) [background]",
                ("/work/harbor", Some("fix a[0]"), true),
            ),
        ] {
            assert_eq!(told(text), Some(known), "{text}");
        }
        for other in ["", "12 passed", "[in src", "[inside src]", "[in src] later"] {
            assert_eq!(told(other), None, "{other}");
        }
    }

    #[test]
    fn a_folder_that_plays_a_reason_is_shown_whole() {
        let (folder, _, _) = told("[in ../other] (x] (Build it)").unwrap();
        assert_eq!(folder, "../other] (x");
    }
}
