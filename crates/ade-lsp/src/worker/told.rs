use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

use serde_json::{Value, json};

use super::counted::Counted;
use super::disk::watches;
use super::{Job, Worker};
use crate::able::Able;
use crate::applying::Applying;
use crate::ask::in_order;
use crate::client::{Heard, Reply};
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
            "diagnostics": { "refreshSupport": true },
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

fn answers(jobs: Sender<Job>, key: Key, turn: u64) -> impl Fn(&str, &Value, Reply) {
    move |method: &str, params: &Value, reply: Reply| {
        let result = match method {
            "workspace/applyEdit" => {
                let edits = params.get("edit").map(rewritten);
                let edits = edits.unwrap_or_else(|| Ok(Vec::new()));
                jobs.send(Job::Rewrites(edits, Applying::over(reply))).ok();
                return;
            }
            "workspace/configuration" => settings_asked(key.tongue, params),
            "client/registerCapability" | "client/unregisterCapability" => {
                let learned = Job::Learned(key.clone(), turn, method.to_owned(), params.clone());
                jobs.send(learned).ok();
                Value::Null
            }
            "workspace/workspaceFolders" => json!([{
                "uri": uri::of(&key.root),
                "name": key.root.file_name().unwrap_or_default().to_string_lossy(),
            }]),
            "window/showDocument" => json!({ "success": false }),
            "workspace/diagnostic/refresh" => {
                jobs.send(Job::LooksAgain(key.clone())).ok();
                Value::Null
            }
            "window/workDoneProgress/create" | "window/showMessageRequest" => Value::Null,
            method if method.ends_with("/refresh") => Value::Null,
            _ => return reply.does_not_know(method),
        };
        reply.gives(&result);
    }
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
        let answers = answers(self.jobs.clone(), key.clone(), turn);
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
        self.looks_again(key);
    }

    pub(super) fn looks_again(&mut self, key: &Key) {
        let server = self.servers.get(key);
        let paths = server.map(|server| server.book.paths().cloned().collect());
        let paths: Vec<PathBuf> = paths.unwrap_or_default();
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
        self.looks_again(key);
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
                let has_read = is_quiet == Some(true);
                server.owes_a_check |= has_read && (server.is_restless || !server.has_read);
                server.has_read |= has_read;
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
        let counted = Counted::on(server.book.page(&path), version, told.unwrap_or_default());
        let Some(counted) = counted else {
            return;
        };
        let of = counted.text();
        server.pushed.insert(path.clone(), counted);
        self.tells_the_mistakes(key, &path, of);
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
                let told = answer.get_mut("items").map(Value::take);
                let told = told.filter(Value::is_array);
                let page = server.book.page(path);
                let counted = told.and_then(|told| Counted::on(page, Some(version), told));
                if let Some(counted) = counted {
                    let of = counted.text();
                    server.pulled.insert(path.to_owned(), counted);
                    self.tells_the_mistakes(key, path, of);
                }
            }
            Err(error) if error.is_to_be_asked_again() => self.looks_soon(key, path),
            Err(_) => {}
        }
    }

    fn tells_the_mistakes(&self, key: &Key, path: &Path, of: Option<Arc<str>>) {
        let (Some(server), Some(of)) = (self.servers.get(key), of) else {
            return;
        };
        let told = [&server.pushed, &server.pulled];
        let told = told.into_iter().filter_map(|told| told.get(path));
        let mistakes = told.flat_map(|told| told.mistakes_in(&of)).collect();
        (self.tells)(Event::Mistakes {
            path: path.to_owned(),
            of,
            mistakes: in_order(mistakes),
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
