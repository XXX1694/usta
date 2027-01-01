use std::env;
use std::fs::File;
use std::io::{self, BufReader, Write as _};
use std::process::{Command, exit};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ade_lsp::place::{Lines, Position};
use serde_json::{Value, json};

pub const MODE: &str = "USTA_TEST_SERVER_MODE";
pub const LOG: &str = "USTA_TEST_SERVER_LOG";
pub const OTHER: &str = "USTA_TEST_SERVER_OTHER";
const LATE: Duration = Duration::from_millis(400);

fn hears(from: &mut impl io::BufRead) -> Option<Value> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if from.read_line(&mut line).ok()? == 0 {
            return None;
        }
        match line.trim().strip_prefix("Content-Length: ") {
            Some(told) => length = told.parse().ok()?,
            None if line.trim().is_empty() && length > 0 => break,
            None => {}
        }
    }
    let mut body = vec![0; length];
    from.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

#[derive(Clone)]
struct Says(Arc<Mutex<io::Stdout>>);

impl Says {
    fn says(&self, message: &Value) {
        let body = message.to_string();
        let mut out = self.0.lock().unwrap();
        write!(out, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        out.flush().unwrap();
    }

    fn tells(&self, method: &str, params: &Value) {
        self.says(&json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    fn asks(&self, method: &str, params: &Value) {
        let id = "from the server";
        self.says(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
    }

    fn answers(&self, id: &Value, result: &Value) {
        self.says(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }
}

fn range(lines: &Lines<'_>, from: usize, to: usize) -> Value {
    let told = |offset: usize| {
        let Position { line, wide } = lines.position(offset);
        json!({ "line": line, "character": wide })
    };
    json!({ "start": told(from), "end": told(to) })
}

fn heard(position: &Value) -> Position {
    let number = |name: &str| usize::try_from(position[name].as_u64().unwrap()).unwrap();
    Position {
        line: number("line"),
        wide: number("character"),
    }
}

fn changed(text: &mut String, changes: &Value) {
    for change in changes.as_array().unwrap() {
        let new = change["text"].as_str().unwrap();
        let Some(range) = change.get("range") else {
            new.clone_into(text);
            continue;
        };
        let lines = Lines::of(text);
        let place = lines.offset(heard(&range["start"]))..lines.offset(heard(&range["end"]));
        text.replace_range(place, new);
    }
}

fn word_at(text: &str, position: &Value) -> String {
    let at = Lines::of(text).offset(heard(position));
    let is_of_a_word = |letter: &char| letter.is_alphanumeric() || *letter == '_';
    let before = text[..at].chars().rev().take_while(is_of_a_word).count();
    let start = text[..at].chars().count() - before;
    text.chars().skip(start).take_while(is_of_a_word).collect()
}

fn mistakes(text: &str, word: &str) -> Value {
    let lines = Lines::of(text);
    let found = text.match_indices(word);
    let found = found.map(|(at, word)| {
        json!({ "range": range(&lines, at, at + word.len()), "message": format!("{word}!") })
    });
    found.collect()
}

fn definition(text: &str, address: &Value, position: &Value) -> Value {
    let word = word_at(text, position);
    let Some(at) = text.find(&format!("fn {word}")) else {
        return Value::Null;
    };
    let lines = Lines::of(text);
    json!([{ "uri": address, "range": range(&lines, at + 3, at + 3 + word.len()) }])
}

fn functions(text: &str, address: &Value) -> Value {
    let lines = Lines::of(text);
    let found = text.match_indices("fn ").map(|(at, word)| {
        let start = at + word.len();
        let name: String = text[start..].chars().take_while(|it| *it != '(').collect();
        let place = range(&lines, start, start + name.len());
        let location = json!({ "uri": address, "range": place });
        json!({ "name": name, "kind": 12, "location": location })
    });
    found.collect()
}

fn edits_of(text: &str, was: &str, now: &str) -> Value {
    let lines = Lines::of(text);
    let found = text.match_indices(was);
    let found = found
        .map(|(at, word)| json!({ "range": range(&lines, at, at + word.len()), "newText": now }));
    found.collect()
}

fn references(text: &str, address: &Value, position: &Value) -> Value {
    let word = word_at(text, position);
    let lines = Lines::of(text);
    let found = text.match_indices(word.as_str());
    let found = found
        .map(|(at, word)| json!({ "uri": address, "range": range(&lines, at, at + word.len()) }));
    found.collect()
}

#[test]
fn serves() {
    let (Ok(mode), Some(log)) = (env::var(MODE), env::var_os(LOG)) else {
        return;
    };
    let mut log = File::options().append(true).create(true).open(log).unwrap();
    let is = |wanted: &str| mode.split(',').any(|mode| mode == wanted);
    let says = Says(Arc::new(Mutex::new(io::stdout())));
    let mut from = BufReader::new(io::stdin());
    let mut text = String::new();
    let mut address = Value::Null;
    let mut is_first_question = true;
    let mut earlier = Value::Null;
    let mut said = Value::Null;
    writeln!(log, "began {}", std::process::id()).unwrap();
    if is("refuses") {
        eprintln!("the toolchain is not there");
        exit(1);
    }
    if is("has-a-child") {
        let mut child = Command::new("/bin/sleep").arg("600").spawn().unwrap();
        writeln!(log, "child {}", child.id()).unwrap();
        thread::spawn(move || child.wait());
    }
    while let Some(message) = hears(&mut from) {
        let method = message["method"].as_str().unwrap_or_default().to_owned();
        let (id, params) = (message["id"].clone(), &message["params"]);
        match method.as_str() {
            "" => writeln!(log, "heard {}", message["result"]).unwrap(),
            method => writeln!(log, "{method}").unwrap(),
        }
        match method.as_str() {
            "initialize" if is("never-begins") => {}
            "textDocument/hover" if is("hangs") => {}
            "initialize" => {
                let mut able = json!({
                    "definitionProvider": true,
                    "hoverProvider": true,
                    "textDocumentSync": 2,
                });
                if is("knows-all") {
                    able["completionProvider"] = json!({ "resolveProvider": true });
                    able["renameProvider"] = json!(true);
                    able["codeActionProvider"] = json!({ "resolveProvider": true });
                    able["executeCommandProvider"] = json!({ "commands": ["shout"] });
                    able["documentFormattingProvider"] = json!(true);
                    able["referencesProvider"] = json!(true);
                    able["documentSymbolProvider"] = json!(true);
                    able["workspaceSymbolProvider"] = json!(true);
                }
                if is("pulls") {
                    able["diagnosticProvider"] = json!({});
                }
                says.answers(&id, &json!({ "capabilities": able }));
                if is("reads") {
                    says.tells("experimental/serverStatus", &json!({ "quiescent": false }));
                }
            }
            "textDocument/didOpen" => {
                address = params["textDocument"]["uri"].clone();
                params["textDocument"]["text"]
                    .as_str()
                    .unwrap()
                    .clone_into(&mut text);
                writeln!(log, "text {text:?}").unwrap();
            }
            "textDocument/didChange" => {
                changed(&mut text, &params["contentChanges"]);
                writeln!(log, "text {text:?}").unwrap();
            }
            "textDocument/definition" => {
                let answer = definition(&text, &params["textDocument"]["uri"], &params["position"]);
                let is_late = is("first-is-late") && std::mem::take(&mut is_first_question);
                let says = says.clone();
                thread::spawn(move || {
                    if is_late {
                        thread::sleep(LATE);
                    }
                    says.answers(&id, &answer);
                });
            }
            "textDocument/completion" => {
                let import =
                    json!([{ "range": range(&Lines::of(""), 0, 0), "newText": "use map;\n" }]);
                let items = json!([
                    { "label": "HashSet", "sortText": "2" },
                    { "label": "HashMap", "sortText": "1", "detail": "map", "data": import },
                    { "label": "has_all", "sortText": "0", "insertTextFormat": 2,
                      "insertText": "has_all(${1:list}, ${2:of})$0" },
                ]);
                says.answers(&id, &json!({ "isIncomplete": false, "items": items }));
            }
            "completionItem/resolve" => {
                let mut item = params.clone();
                item["additionalTextEdits"] = item["data"].take();
                says.answers(&id, &item);
            }
            "textDocument/codeAction" => {
                let count = params["context"]["diagnostics"].as_array().unwrap().len();
                let shout = json!({ "title": "shout", "command": "shout" });
                says.answers(
                    &id,
                    &json!([
                        { "title": "Shout", "kind": "refactor", "command": shout },
                        { "title": format!("Remove {count}"), "kind": "quickfix", "data": "bad" },
                    ]),
                );
            }
            "codeAction/resolve" => {
                let mut whole = params.clone();
                let edits = edits_of(&text, "bad\n", "");
                whole["edit"] = json!({ "changes": { address.as_str().unwrap(): edits } });
                says.answers(&id, &whole);
            }
            "workspace/executeCommand" => {
                let edits = edits_of(&text, "total", "TOTAL");
                let edit = json!({ "changes": { address.as_str().unwrap(): edits } });
                says.asks("workspace/applyEdit", &json!({ "edit": edit }));
                says.answers(&id, &Value::Null);
            }
            "textDocument/rename" if is("moves-files") => {
                let moved = json!({ "kind": "rename", "oldUri": address, "newUri": address });
                says.answers(&id, &json!({ "documentChanges": [moved] }));
            }
            "textDocument/rename" => {
                let new = &params["newName"];
                let places = references(&text, &address, &params["position"]);
                let edits = places.as_array().unwrap().iter();
                let edits = edits.map(|it| json!({ "range": it["range"], "newText": new }));
                let edits: Value = edits.collect();
                let mut changes = json!({ address.as_str().unwrap(): edits });
                let other = env::var(OTHER).unwrap_or_default();
                if !other.is_empty() {
                    changes[other] =
                        json!([{ "range": range(&Lines::of("total"), 0, 5), "newText": new }]);
                }
                says.answers(&id, &json!({ "changes": changes }));
            }
            "textDocument/formatting" => {
                let lines = Lines::of(&text);
                let doubled = text.match_indices("  ");
                let edits = doubled
                    .map(|(at, _)| json!({ "range": range(&lines, at, at + 2), "newText": " " }));
                says.answers(&id, &edits.collect());
            }
            "textDocument/references" => {
                says.answers(&id, &references(&text, &address, &params["position"]));
            }
            "textDocument/documentSymbol" | "workspace/symbol" => {
                says.answers(&id, &functions(&text, &address));
            }
            "textDocument/hover" => {
                let word = word_at(&text, &params["position"]);
                says.answers(&id, &json!({ "contents": word }));
            }
            "textDocument/diagnostic" => {
                says.answers(
                    &id,
                    &json!({ "kind": "full", "items": mistakes(&text, "wrong") }),
                );
            }
            "$/cancelRequest" => writeln!(log, "cancelled {}", params["id"]).unwrap(),
            "shutdown" => says.answers(&id, &Value::Null),
            "exit" => exit(0),
            _ => {}
        }
        if method.starts_with("textDocument/did") {
            if text.contains("crash") {
                eprintln!("a bug of the server");
                exit(3);
            }
            let document = &params["textDocument"];
            let told = json!({
                "uri": document["uri"],
                "version": document["version"],
                "diagnostics": mistakes(&text, "bad"),
            });
            let counted_before = std::mem::replace(&mut earlier, told.clone());
            let told = match is("lags") && method.ends_with("didChange") {
                true => counted_before,
                false => told,
            };
            let is_said_already = is("once") && told["diagnostics"] == said;
            if !is_said_already {
                if is("once") {
                    let count = told["diagnostics"].as_array().map_or(0, Vec::len);
                    writeln!(log, "said {count} of version {}", told["version"]).unwrap();
                }
                said = told["diagnostics"].clone();
                says.tells("textDocument/publishDiagnostics", &told);
            }
            if is("reads") {
                says.tells("experimental/serverStatus", &json!({ "quiescent": true }));
            }
        }
    }
    writeln!(log, "nobody speaks").unwrap();
    exit(0);
}
