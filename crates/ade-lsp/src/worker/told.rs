use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

use ade_files::RootWatch;
use serde_json::{Value, json};

use super::{Job, Worker};
use crate::able::Able;
use crate::ask::mistakes;
use crate::client::Heard;
use crate::error::LspError;
use crate::life::Happened;
use crate::offer::rewritten;
use crate::pool::{Event, Key};
use crate::process::Process;
use crate::recipe::Tongue;
use crate::uri;

const LOOKS_AFTER: Duration = Duration::from_millis(300);
const PULLS: &str = "diagnosticProvider";

fn capabilities() -> Value {
    json!({
        "general": { "positionEncodings": ["utf-16"] },
        "window": { "workDoneProgress": true },
        "workspace": {
            "configuration": true,
            "workspaceFolders": true,
            "didChangeWatchedFiles": { "dynamicRegistration": true },
            "symbol": {},
            "workspaceEdit": { "documentChanges": true },
            "applyEdit": true,
            "executeCommand": {},
        },
        "textDocument": {
            "synchronization": { "didSave": true },
            "publishDiagnostics": { "versionSupport": true },
            "diagnostic": { "dynamicRegistration": true },
            "definition": { "linkSupport": true },
            "references": {},
            "hover": { "contentFormat": ["markdown", "plaintext"] },
            "documentSymbol": { "hierarchicalDocumentSymbolSupport": true },
            "completion": {
                "contextSupport": true,
                "completionList": { "itemDefaults": ["editRange", "insertTextFormat"] },
                "completionItem": {
                    "snippetSupport": true,
                    "insertReplaceSupport": true,
                    "labelDetailsSupport": true,
                    "resolveSupport": { "properties": ["additionalTextEdits"] },
                },
            },
            "rename": {},
            "codeAction": {
                "codeActionLiteralSupport": {
                    "codeActionKind": { "valueSet": ["quickfix", "refactor", "source"] },
                },
                "isPreferredSupport": true,
                "disabledSupport": true,
                "dataSupport": true,
                "resolveSupport": { "properties": ["edit"] },
            },
            "formatting": {},
        },
        "experimental": { "serverStatusNotification": true },
    })
}

fn beginning(key: &Key) -> Value {
    let address = uri::of(&key.root);
    let name = key.root.file_name().unwrap_or_default().to_string_lossy();
    json!({
        "processId": std::process::id(),
        "clientInfo": { "name": "Usta" },
        "rootUri": address,
        "workspaceFolders": [{ "uri": address, "name": name }],
        "capabilities": capabilities(),
        "initializationOptions": key.tongue.settings(),
    })
}

fn settings_asked(tongue: Tongue, params: &Value) -> Value {
    let items = params.get("items").and_then(Value::as_array);
    let setting = |item: &Value| {
        let section = item.get("section").and_then(Value::as_str).unwrap_or("");
        match section.strip_prefix(tongue.section()) {
            Some("") => tongue.settings(),
            Some(rest) => {
                let settings = tongue.settings();
                let steps = rest.split('.').filter(|step| !step.is_empty());
                let path = steps.fold(String::new(), |path, step| format!("{path}/{step}"));
                settings.pointer(&path).cloned().unwrap_or_default()
            }
            None => Value::Null,
        }
    };
    items.into_iter().flatten().map(setting).collect()
}

fn watches(key: &Key, jobs: Sender<Job>) -> Option<RootWatch> {
    let tongue = key.tongue;
    let is_wanted = move |path: &Path| Tongue::of_path(path) == Some(tongue);
    let watch = RootWatch::begin(&key.root, is_wanted, move |paths| {
        jobs.send(Job::ChangedOnTheDisk(paths)).ok();
    });
    watch
        .inspect_err(|error| tracing::warn!(%error, "a language server does not hear of the disk"))
        .ok()
}

impl Worker {
    pub(super) fn starts(&mut self, key: &Key) {
        self.makes_room(key);
        let Some(server) = self.servers.get_mut(key) else {
            return;
        };
        server.turn += 1;
        server.forgets_what_was_told();
        let turn = server.turn;
        let answers = {
            let (jobs, key) = (self.jobs.clone(), key.clone());
            move |method: &str, params: &Value| match method {
                "workspace/configuration" => Some(settings_asked(key.tongue, params)),
                "client/registerCapability" | "client/unregisterCapability" => {
                    let learned =
                        Job::Learned(key.clone(), turn, method.to_owned(), params.clone());
                    jobs.send(learned).ok();
                    Some(Value::Null)
                }
                "window/workDoneProgress/create" | "window/showMessageRequest" => Some(Value::Null),
                "workspace/workspaceFolders" => Some(json!([{
                    "uri": uri::of(&key.root),
                    "name": key.root.file_name().unwrap_or_default().to_string_lossy(),
                }])),
                "workspace/applyEdit" => {
                    let edits = params.get("edit").map(rewritten);
                    let edits = edits.unwrap_or_else(|| Ok(Vec::new()));
                    let is_something = edits.as_ref().is_ok_and(|edits| !edits.is_empty());
                    jobs.send(Job::Rewrites(key.clone(), edits)).ok();
                    Some(json!({ "applied": is_something }))
                }
                "window/showDocument" => Some(json!({ "success": false })),
                method if method.ends_with("/refresh") => Some(Value::Null),
                _ => None,
            }
        };
        let hears = {
            let (jobs, key) = (self.jobs.clone(), key.clone());
            move |heard: Heard| {
                jobs.send(Job::Heard(key.clone(), turn, heard)).ok();
            }
        };
        let recipe = server.recipe;
        let recipe = recipe.unwrap_or_else(|| key.tongue.recipe(&key.root));
        let program = server.program.clone();
        let started =
            program.map(|program| Process::start(&program, &key.root, recipe.args, answers, hears));
        match started {
            Some(Ok(process)) => {
                let (jobs, of) = (self.jobs.clone(), key.clone());
                process
                    .client
                    .ask_and_heed("initialize", &beginning(key), move |answer| {
                        jobs.send(Job::Begun(of, turn, answer)).ok();
                    });
                server.process = Some(process);
            }
            Some(Err(error)) => {
                tracing::warn!(%error, "a language server did not start");
                self.happens(key, Happened::Fell);
            }
            None => self.happens(key, Happened::Fell),
        }
    }

    pub(super) fn has_begun(&mut self, key: &Key, turn: u64, answer: Result<Value, LspError>) {
        let Some(server) = self.servers.get_mut(key).filter(|it| it.turn == turn) else {
            return;
        };
        match answer {
            Ok(answer) => {
                server.able = Able::told(&answer);
                server.watch = watches(key, self.jobs.clone());
                self.happens(key, Happened::Answered);
            }
            Err(error) => {
                tracing::warn!(%error, "a language server refused to begin");
                self.happens(key, Happened::Fell);
            }
        }
    }

    pub(super) fn opens_the_files(&mut self, key: &Key) {
        let Some(server) = self.servers.get_mut(key) else {
            return;
        };
        server.tell("initialized", Some(&json!({})));
        for opened in server.book.everything() {
            server.tell("textDocument/didOpen", Some(&opened));
        }
        for question in std::mem::take(&mut server.questions) {
            server.asks(question);
        }
        let paths: Vec<PathBuf> = server.book.paths().cloned().collect();
        for path in paths {
            self.looks_soon(key, &path);
        }
    }

    pub(super) fn learns(&mut self, key: &Key, turn: u64, method: &str, params: &Value) {
        let Some(server) = self.servers.get_mut(key).filter(|it| it.turn == turn) else {
            return;
        };
        match method {
            "client/registerCapability" => server.able.learns(params),
            _ => server.able.unlearns(params),
        }
        let paths: Vec<PathBuf> = server.book.paths().cloned().collect();
        for path in paths {
            self.looks_soon(key, &path);
        }
    }

    pub(super) fn hears(&mut self, key: &Key, turn: u64, heard: Heard) {
        let Some(server) = self.servers.get_mut(key).filter(|it| it.turn == turn) else {
            return;
        };
        let Heard::Told { method, params } = heard else {
            server.forgets_the_process();
            return self.happens(key, Happened::Fell);
        };
        let before = server.standing();
        match method.as_str() {
            "textDocument/publishDiagnostics" => self.has_pushed(key, params),
            "experimental/serverStatus" => {
                let is_quiet = params.get("quiescent").and_then(Value::as_bool);
                server.is_restless = is_quiet == Some(false);
            }
            "$/progress" => {
                let errand = params.get("token").map(Value::to_string);
                let kind = params.pointer("/value/kind").and_then(Value::as_str);
                match (errand, kind) {
                    (Some(errand), Some("begin")) => server.errands.push(errand),
                    (Some(errand), Some("end")) => {
                        server.errands.retain(|known| *known != errand);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        self.tells_how_it_stands(key, Some(&before));
    }

    fn has_pushed(&mut self, key: &Key, mut params: Value) {
        let path = params
            .get("uri")
            .and_then(Value::as_str)
            .and_then(uri::path);
        let (Some(path), Some(server)) = (path, self.servers.get_mut(key)) else {
            return;
        };
        let version = params.get("version").and_then(Value::as_i64);
        let told = params.get_mut("diagnostics").map(Value::take);
        let told = told.and_then(|told| match told {
            Value::Array(told) => Some(told),
            _ => None,
        });
        server.pushed.insert(path.clone(), told.unwrap_or_default());
        self.tells_the_mistakes(key, &path, version);
    }

    pub(super) fn has_pulled(
        &mut self,
        key: &Key,
        turn: u64,
        path: &Path,
        version: i64,
        answer: Result<Value, LspError>,
    ) {
        let Some(server) = self.servers.get_mut(key).filter(|it| it.turn == turn) else {
            return;
        };
        match answer {
            Ok(mut answer) => {
                if let Some(Value::Array(told)) = answer.get_mut("items").map(Value::take) {
                    server.pulled.insert(path.to_owned(), told);
                    self.tells_the_mistakes(key, path, Some(version));
                }
            }
            Err(error) if error.is_to_be_asked_again() => self.looks_soon(key, path),
            Err(_) => {}
        }
    }

    fn tells_the_mistakes(&self, key: &Key, path: &Path, version: Option<i64>) {
        let server = self.servers.get(key);
        let Some((server, page)) = server.and_then(|it| Some((it, it.book.page(path)?))) else {
            return;
        };
        let of = page.text_of(version);
        let told = [&server.pushed, &server.pulled];
        let told = told.into_iter().filter_map(|told| told.get(path)).flatten();
        let mistakes = mistakes(&told.cloned().collect(), &of);
        (self.tells)(Event::Mistakes {
            path: path.to_owned(),
            of,
            mistakes,
        });
    }

    pub(super) fn looks_soon(&mut self, key: &Key, path: &Path) {
        let due = self.now() + LOOKS_AFTER;
        if let Some(server) = self.servers.get_mut(key).filter(|it| it.able.can(PULLS)) {
            server.looks_at.insert(path.to_owned(), due);
        }
    }

    pub(super) fn looks_at_what_is_due(&mut self, key: &Key) {
        let now = self.now();
        let Some(server) = self.servers.get_mut(key) else {
            return;
        };
        let due = server.looks_at.extract_if(.., |_, due| *due <= now);
        let due: Vec<PathBuf> = due.map(|(path, _)| path).collect();
        for path in due {
            let (Some(client), Some(page)) = (server.client(), server.book.page(&path)) else {
                continue;
            };
            let (version, turn) = (page.version, server.turn);
            let (jobs, of) = (self.jobs.clone(), key.clone());
            let params = json!({ "textDocument": { "uri": uri::of(&path) } });
            client.ask_and_heed("textDocument/diagnostic", &params, move |answer| {
                jobs.send(Job::HasMistakes(of, turn, path, version, answer))
                    .ok();
            });
        }
    }
}
