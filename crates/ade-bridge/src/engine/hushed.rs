mod named;

use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::veil::{HIDDEN, Values, without_named};
use ade_core::{EventBus, is_private};
use serde_json::Value;

use self::named::{Places, fetches_a_secret, is_private_word, is_surely_a_file, words};
use super::room::Errand;
use crate::describe::output;
use crate::event::HookKind;
use crate::overwrite::within;
use crate::server::Incoming;

const PATHS: [&str; 3] = ["file_path", "path", "notebook_path"];
const TOLD_IN: [&str; 5] = ["stdout", "stderr", "content", "result", "text"];
const EXIT_CODE: &str = "Exit code";
const LEARNED_ON_THE_WAY: &str = "learned on the way";
const LONGEST: usize = 256 * 1024;
const LONGEST_SEARCH: Duration = Duration::from_secs(5);
const QUOTES: [char; 3] = ['"', '\'', '`'];
const APART: [char; 6] = ['"', '\'', '`', '/', '|', '#'];

pub(super) async fn learns(bus: &EventBus, folder: PathBuf) {
    let root = folder.clone();
    let read = tokio::task::spawn_blocking(move || ade_git::secrets_of(&root));
    if let Ok(values) = read.await {
        bus.hides(&folder, values);
    }
}

pub(super) fn learns_beside(bus: &EventBus, folder: &Path) {
    let (bus, folder) = (bus.clone(), folder.to_owned());
    tokio::spawn(async move { learns(&bus, folder).await });
}

#[derive(Clone)]
struct Lesson {
    at: Option<PathBuf>,
    folder: PathBuf,
    input: Value,
    printed: Option<String>,
}

struct Learned {
    values: Values,
    is_out_of_sight: bool,
}

impl Lesson {
    fn learned_by_its_words(self) -> Values {
        let command = self.input.get("command").and_then(Value::as_str);
        let assigned = command.map(|command| {
            let named = words(command).filter(|word| is_private_word(word));
            assigned_in(command, &named.map(str::to_owned).collect::<Vec<_>>())
        });
        let printed = self.printed.unwrap_or_default();
        let named = Values::named_in(&printed);
        let mut told: Vec<String> = assigned.into_iter().chain([printed]).collect();
        let paths = PATHS.iter().filter_map(|name| self.input.get(name));
        if paths.filter_map(Value::as_str).any(is_private) {
            texts_in(&self.input, &mut told);
        }
        Values::together(&[named, Values::written_in(told)])
    }

    fn learned(self) -> Learned {
        let places = Places::new(self.at.as_deref(), &self.folder, std::env::home_dir());
        let said = |name: &str| self.input.get(name).and_then(Value::as_str);
        let paths = PATHS.into_iter().filter_map(said);
        let paths: Vec<&str> = paths.filter(|path| is_private(path)).collect();
        let files: Vec<PathBuf> = paths.iter().flat_map(|path| places.files(path)).collect();
        let mut told = Vec::new();
        if !paths.is_empty() {
            texts_in(&self.input, &mut told);
        }
        let mut is_out_of_sight = said("glob").is_some_and(is_private_word);
        let mut values = Vec::new();
        if let Some(command) = said("command") {
            let named = places.named_in(command);
            told.push(assigned_in(command, &named.words));
            is_out_of_sight |= named.is_out_of_sight;
            for file in named.files {
                let reading = ade_git::read_secrets(&file);
                is_out_of_sight |= !reading.is_whole && named.read.contains(&file);
                values.push(reading.values);
            }
        }
        if let Some(printed) = self.printed {
            values.push(Values::named_in(&printed));
            told.extend(is_out_of_sight.then_some(printed));
        }
        values.push(ade_git::secrets_in(files));
        values.push(Values::written_in(told));
        Learned {
            values: Values::together(&values),
            is_out_of_sight,
        }
    }
}

pub(super) async fn learns_from(errand: &mut Errand, folder: &Path, bus: &EventBus) {
    let Errand::Hook(message) = errand else {
        return;
    };
    let (Incoming::Event { event, .. } | Incoming::Ask { event, .. }) = &mut **message else {
        return;
    };
    let (input, printed) = match &mut event.kind {
        HookKind::UserPromptSubmit { .. } => return learns_beside(bus, folder),
        HookKind::PreToolUse(call) => (&call.tool_input, None),
        HookKind::PermissionRequest { tool_input, .. } => (&*tool_input, None),
        HookKind::PostToolUse {
            tool_input,
            tool_response,
            ..
        } => (&*tool_input, Some(tool_response)),
        HookKind::PostToolUseFailure {
            tool_input, error, ..
        } => (&*tool_input, Some(error)),
        _ => return,
    };
    let names_a_file = names_a_private_file(input);
    let printed_text = printed.as_ref().map(|printed| output(printed, LONGEST));
    let command = input.get("command").and_then(Value::as_str);
    let is_telling = command.is_some_and(|command| {
        let mut printed = printed_text.iter();
        fetches_a_secret(command) || printed.any(|text| without_named(text) != text.as_str())
    });
    if !names_a_file && !is_telling {
        return;
    }
    let lesson = Lesson {
        at: event.common.cwd.clone(),
        folder: folder.to_owned(),
        input: input.clone(),
        printed: printed_text,
    };
    let place = folder.join(LEARNED_ON_THE_WAY);
    let (late, there, root) = (lesson.clone(), bus.clone(), folder.to_owned());
    let kept_at = place.clone();
    let seeks = move || {
        if names_a_file {
            there.hides(&root, ade_git::secrets_of(&root));
        }
        let learned = lesson.learned();
        there.hides_also(&kept_at, &learned.values);
        learned.is_out_of_sight
    };
    let found = within(LONGEST_SEARCH, seeks).await;
    if found.is_none() {
        tracing::warn!("the secrets of a folder were not found in time, the output is hidden");
        bus.hides_also(&place, &late.learned_by_its_words());
    }
    if let Some(printed) = printed.filter(|_| found.unwrap_or(true)) {
        hides_all(printed);
    }
}

fn names_a_private_file(input: &Value) -> bool {
    match input {
        Value::String(text) => words(text).any(is_private_word),
        Value::Array(all) => all.iter().any(names_a_private_file),
        Value::Object(all) => all.values().any(names_a_private_file),
        _ => false,
    }
}

fn texts_in(input: &Value, told: &mut Vec<String>) {
    match input {
        Value::String(text) => told.push(text.clone()),
        Value::Array(all) => all.iter().for_each(|one| texts_in(one, told)),
        Value::Object(all) => all
            .iter()
            .filter(|(name, _)| !PATHS.contains(&name.as_str()))
            .for_each(|(_, one)| texts_in(one, told)),
        _ => {}
    }
}

fn assigned_in(command: &str, named: &[String]) -> String {
    let command = command.replace("\\n", "\n");
    let below = command.lines().skip(1);
    let in_quotes = command.split(QUOTES).skip(1).step_by(2);
    let parts = command.split(|letter: char| letter.is_whitespace() || APART.contains(&letter));
    let all = below
        .chain(in_quotes)
        .chain(command.split_whitespace())
        .chain(parts);
    let names_a_file = |line: &str| {
        let mut files = named.iter().filter(|word| is_surely_a_file(word));
        files.any(|file| line.ends_with(file.as_str()))
    };
    let told: Vec<&str> = all
        .filter(|line| !refers_to_another(line) && !names_a_file(line))
        .collect();
    told.join("\n")
}

fn refers_to_another(line: &str) -> bool {
    let value = line.split_once(['=', ':']).map_or("", |(_, value)| value);
    let value =
        value.trim_start_matches(|it: char| it.is_whitespace() || QUOTES[..2].contains(&it));
    let of_a_shell = |rest: &str| {
        rest.starts_with(|it: char| matches!(it, '(' | '{' | '_') || it.is_ascii_alphabetic())
    };
    value.starts_with('`') || value.strip_prefix('$').is_some_and(of_a_shell)
}

fn hides_all(printed: &mut Value) {
    match printed {
        Value::Null => {}
        Value::Object(fields) => {
            let mut instead = HIDDEN;
            for name in TOLD_IN {
                let text = fields.get_mut(name);
                if let Some(text) = text.filter(|text| text.as_str() != Some("")) {
                    *text = Value::from(std::mem::take(&mut instead));
                }
            }
        }
        other => {
            let said = other.as_str().unwrap_or_default();
            let code = said.lines().next().filter(|it| it.starts_with(EXIT_CODE));
            *other = Value::from(match code {
                Some(code) => format!("{code}\n{HIDDEN}"),
                None => HIDDEN.to_owned(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_private_file_is_seen_in_what_a_tool_is_asked() {
        for input in [
            json!({ "command": "cat .env" }),
            json!({ "command": "cat .env*" }),
            json!({ "command": "KEY=$(cut -d= -f2 web/.env.local) npm start" }),
            json!({ "file_path": "/work/shop/.env" }),
            json!({ "command": "openssl rsa -in \"certs/server.key\"" }),
        ] {
            assert!(names_a_private_file(&input), "{input}");
        }
        for input in [
            json!({ "command": "cargo test --workspace" }),
            json!({ "file_path": "src/env.rs", "content": "let a = 1;" }),
            json!({ "command": "cat .env.example" }),
        ] {
            assert!(!names_a_private_file(&input), "{input}");
        }
    }

    #[test]
    fn what_a_command_gives_a_name_to_is_learned_before_it_runs() {
        let hides = |command: &str| {
            let told = assigned_in(command, &[".env".to_owned()]);
            let values = Values::written_in([told]);
            values.veiled(command).unwrap_or_else(|| command.to_owned())
        };
        for command in [
            "echo \"PASS=correct-horse\" >> .env",
            "sed -i '' 's/^PASS=.*/PASS=correct-horse/' .env",
            "tee .env <<EOF\nPASS=correct-horse\nEOF",
        ] {
            assert!(!hides(command).contains("correct-horse"), "{command}");
        }
        for command in [
            "TOKEN=$(cat .env | cut -d= -f2) npm start",
            "API_KEY=\"$OTHER_KEY\" node --env-file=.env a.js",
            "docker compose --env-file .env up",
        ] {
            assert_eq!(hides(command), command);
        }
    }

    #[test]
    fn the_place_of_a_private_file_is_no_secret() {
        let mut told = Vec::new();
        let input = json!({ "file_path": "/work/shop/.env", "content": "PASS=correct-horse" });
        texts_in(&input, &mut told);
        assert_eq!(told, ["PASS=correct-horse"]);
    }

    #[test]
    fn a_hidden_print_keeps_how_the_command_ended() {
        let mut failed = json!("Exit code 2\nDB_PASSWORD=correct-horse");
        hides_all(&mut failed);
        assert_eq!(failed, json!(format!("Exit code 2\n{HIDDEN}")));
        let mut done = json!({ "stdout": "PASS=1", "stderr": "", "backgroundTaskId": "b1" });
        hides_all(&mut done);
        let hidden = json!({ "stdout": HIDDEN, "stderr": "", "backgroundTaskId": "b1" });
        assert_eq!(done, hidden);
    }
}
