use std::path::PathBuf;
use std::process::ExitStatus;

use ade_bridge::{HookKind, ToolCall};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::allow::What;
use crate::asks::{Asked, Choices, cancelled};
use crate::calls::Wanted;
use crate::deed::Deed;
use crate::form::{Form, declined};
use crate::life::Life;
use crate::may::{Decision, NOT_ALLOWED, Question, picks};
use crate::said::{seen, word};
use crate::shell::{Run, Words, told};
use crate::speech::{Answer, BAD_WORDS, CANCELLED, INTERNAL, NOT_KNOWN, Refusal};

const NO_TERMINAL: &str = "There is no such terminal";

pub(crate) struct Row {
    call: ToolCall,
    printed: Words,
}

pub(crate) enum Errand {
    Decided {
        id: Value,
        call: String,
        choices: Choices,
        wanted: Wanted,
        decision: Decision,
    },
    Read {
        id: Value,
        place: PathBuf,
        call: Option<ToolCall>,
        answer: Answer,
        decision: Decision,
    },
    Wrote {
        id: Value,
        place: PathBuf,
        deed: Deed,
        answer: Answer,
        decision: Decision,
    },
    MayRun {
        id: Value,
        run: Run,
        row: Option<ToolCall>,
        decision: Decision,
    },
    Answered(Value, Answer),
    Told(String, Value, ExitStatus),
    Ended(String, ExitStatus),
    Noticed {
        call: ToolCall,
        reason: Option<String>,
    },
    Checked(Option<Value>),
}

fn read<T: DeserializeOwned>(about: Value) -> Result<T, Refusal> {
    serde_json::from_value(about).map_err(|error| Refusal::new(BAD_WORDS, error.to_string()))
}

fn ends(call: ToolCall, status: ExitStatus, printed: String) -> HookKind {
    match status.code() {
        Some(0) => HookKind::PostToolUse {
            tool_name: call.tool_name,
            tool_input: call.tool_input,
            tool_use_id: call.tool_use_id,
            tool_response: json!({ "stdout": printed }),
            duration_ms: None,
        },
        code => {
            let code = code.map(|code| format!("Exit code {code}\n"));
            HookKind::PostToolUseFailure {
                tool_name: call.tool_name,
                tool_input: call.tool_input,
                tool_use_id: call.tool_use_id,
                error: format!("{}{printed}", code.unwrap_or_default()).into(),
                is_interrupt: false,
            }
        }
    }
}

impl Life {
    pub(crate) async fn is_asked(&mut self, id: Value, method: &str, about: Value) {
        let whose = word(&about, "sessionId");
        if whose.is_some_and(|whose| whose != self.conversation) {
            return self.refuses(&id, BAD_WORDS, "this session is not open");
        }
        let taken = match method {
            "session/request_permission" => match read(about) {
                Ok(asked) => self.may_it(id.clone(), asked).await,
                Err(_) => {
                    self.link.answers(&id, Ok(cancelled()));
                    Ok(())
                }
            },
            "fs/read_text_file" => read(about).map(|read| self.reads(id.clone(), read)),
            "fs/write_text_file" => read(about).map(|write| self.writes(id.clone(), write)),
            "terminal/create" => match read(about) {
                Ok(run) => {
                    self.may_run(id.clone(), run).await;
                    Ok(())
                }
                Err(refusal) => Err(refusal),
            },
            "terminal/output" | "terminal/wait_for_exit" | "terminal/kill" | "terminal/release" => {
                let name = word(&about, "terminalId").unwrap_or_default();
                self.about_a_terminal(id.clone(), method, name)
            }
            "elicitation/create" => {
                self.fills(id.clone(), &about);
                Ok(())
            }
            _ => Err(Refusal::new(
                NOT_KNOWN,
                format!("Usta does not know {method}"),
            )),
        };
        if let Err(refusal) = taken {
            self.link.answers(&id, Err(refusal));
        }
    }

    fn refuses(&self, id: &Value, code: i64, why: &str) {
        self.link.answers(id, Err(Refusal::new(code, why)));
    }

    pub(crate) fn waits_for_the_person(
        &mut self,
        id: &Value,
        when_cancelled: Answer,
        errand: impl Future<Output = Errand> + Send + 'static,
    ) {
        self.open.push((id.clone(), when_cancelled));
        self.questions.spawn(errand);
    }

    pub(crate) fn question(&self, call: ToolCall, is_known: bool, offers: Vec<String>) -> Question {
        Question {
            speaker: self.speaker.clone(),
            common: self.common(),
            folder: self.folder.clone(),
            call,
            is_known,
            offers,
        }
    }

    async fn may_it(&mut self, id: Value, asked: Asked) -> Result<(), Refusal> {
        let choices = asked.choices();
        self.is_interrupted_by_a_deed().await;
        let named = asked.tool_call.tool_call_id.clone();
        let Some((told, deed, wanted)) = self.calls.asks(asked.tool_call) else {
            return Err(Refusal::new(BAD_WORDS, "a request without a call"));
        };
        for kind in told {
            self.tells(kind).await;
        }
        let lasting = self.yes.lasting_of(&wanted.what).await.len();
        let is_known = lasting > 0 && lasting == wanted.what.len();
        let question = self.question(deed, is_known, choices.offers());
        let asked = id.clone();
        self.waits_for_the_person(&id, Ok(cancelled()), async move {
            Errand::Decided {
                decision: question.decides().await,
                id: asked,
                call: named,
                choices,
                wanted,
            }
        });
        Ok(())
    }

    async fn may_run(&mut self, id: Value, run: Run) {
        let run = run.of(&self.folder);
        let line = run.line();
        let deed = Deed {
            tool: "Bash".to_owned(),
            input: json!({ "command": &line }),
            done: Value::Null,
        };
        let has_a_row = self.calls.runs(&line);
        let call = deed.call(&self.makes("run"));
        if !has_a_row {
            self.is_interrupted_by_a_deed().await;
            self.tells(HookKind::PreToolUse(call.clone())).await;
        }
        let row = (!has_a_row).then(|| call.clone());
        if self.yes.takes_once(&line) {
            return self.runs(&id, &run, row);
        }
        let question = self.question(call, self.yes.lasts_for_the_command(&line), Vec::new());
        let asked = id.clone();
        let cancelled = Err(Refusal::new(CANCELLED, NOT_ALLOWED));
        self.waits_for_the_person(&id, cancelled, async move {
            Errand::MayRun {
                decision: question.decides().await,
                id: asked,
                run,
                row,
            }
        });
    }

    pub(crate) fn runs(&mut self, id: &Value, run: &Run, row: Option<ToolCall>) {
        self.watch.was_done_by_us(&What::Command(run.line()));
        let begun = self.shells.begins(run);
        let name = match begun {
            Ok(name) => name,
            Err(error) => return self.refuses(id, INTERNAL, &error.to_string()),
        };
        self.link.answers(id, Ok(json!({ "terminalId": name })));
        let printed = self.shells.words_of(&name);
        let (Some(call), Some(printed), Some(mut end)) = (row, printed, self.shells.end_of(&name))
        else {
            return;
        };
        self.rows.insert(name.clone(), Row { call, printed });
        self.jobs.spawn(async move {
            let ended = end.wait_for(Option::is_some).await;
            let status = ended.ok().and_then(|status| *status);
            Errand::Ended(name, status.unwrap_or_default())
        });
    }

    pub(crate) async fn terminal_ends(&mut self, name: &str, status: ExitStatus) {
        if let Some(row) = self.rows.remove(name) {
            self.tells(ends(row.call, status, row.printed.so_far()))
                .await;
        }
    }

    pub(crate) async fn tells_the_end(&mut self, name: &str, id: &Value, status: ExitStatus) {
        self.terminal_ends(name, status).await;
        self.link.answers(id, Ok(told(status)));
    }

    fn about_a_terminal(&mut self, id: Value, method: &str, name: &str) -> Result<(), Refusal> {
        let nowhere = || Refusal::new(BAD_WORDS, NO_TERMINAL);
        match method {
            "terminal/output" => {
                let said = self.shells.output(name).ok_or_else(nowhere)?;
                self.link.answers(&id, Ok(said));
            }
            "terminal/wait_for_exit" => {
                let mut end = self.shells.end_of(name).ok_or_else(nowhere)?;
                let name = name.to_owned();
                self.jobs.spawn(async move {
                    let ended = end.wait_for(Option::is_some).await;
                    let status = ended.ok().and_then(|status| *status);
                    Errand::Told(name, id, status.unwrap_or_default())
                });
            }
            _ => {
                let is_there = match method {
                    "terminal/kill" => self.shells.kills(name),
                    _ => self.shells.lets_go_of(name),
                };
                is_there.then_some(()).ok_or_else(nowhere)?;
                self.link.answers(&id, Ok(Value::Null));
            }
        }
        Ok(())
    }

    fn fills(&mut self, id: Value, about: &Value) {
        let Some(form) = Form::read(about) else {
            let what = seen(word(about, "message").unwrap_or_default());
            self.speaker.asked_oddly(what);
            return self.link.answers(&id, Ok(declined()));
        };
        let (speaker, common, asked) = (self.speaker.clone(), self.common(), id.clone());
        let cancelled = Ok(json!({ "action": "cancel" }));
        self.waits_for_the_person(&id, cancelled, async move {
            let picked = picks(&speaker, common, &form.question, &form.labels).await;
            Errand::Answered(asked, Ok(form.filled(picked)))
        });
    }
}

#[cfg(test)]
mod tests;
