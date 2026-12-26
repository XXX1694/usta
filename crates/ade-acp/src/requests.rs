use std::process::ExitStatus;

use ade_bridge::{HookKind, ToolCall};
use ade_core::is_private;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::allow::What;
use crate::asks::{Asked, Choices, cancelled};
use crate::deed::{Deed, changed};
use crate::files::{Read, Write, may_be_written_unasked};
use crate::form::{Form, declined};
use crate::life::Life;
use crate::may::{Decision, NOT_ALLOWED, Question, picks};
use crate::said::{seen, word};
use crate::shell::{Run, told};
use crate::speech::{Answer, BAD_WORDS, CANCELLED, INTERNAL, NOT_KNOWN, Refusal};

const NO_TERMINAL: &str = "There is no such terminal";

pub(crate) enum Errand {
    Decided {
        id: Value,
        call: String,
        choices: Choices,
        what: Vec<What>,
        decision: Decision,
    },
    Wrote {
        id: Value,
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
    Told(Value, Answer),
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

    fn waits_for_the_person(
        &mut self,
        id: &Value,
        when_cancelled: Answer,
        errand: impl Future<Output = Errand> + Send + 'static,
    ) {
        self.open.push((id.clone(), when_cancelled));
        self.questions.spawn(errand);
    }

    fn question(&self, call: ToolCall, is_known: bool, offers: Vec<String>) -> Question {
        Question {
            speaker: self.speaker.clone(),
            common: self.common(),
            call,
            is_known,
            offers,
        }
    }

    async fn may_it(&mut self, id: Value, asked: Asked) -> Result<(), Refusal> {
        let choices = asked.choices();
        self.is_interrupted_by_a_deed().await;
        let named = asked.tool_call.tool_call_id.clone();
        let Some((told, deed, what)) = self.calls.asks(asked.tool_call) else {
            return Err(Refusal::new(BAD_WORDS, "a request without a call"));
        };
        for kind in told {
            self.tells(kind).await;
        }
        let is_known = !what.is_empty() && what.iter().all(|what| self.yes.lasts_for(what));
        let question = self.question(deed, is_known, choices.offers());
        let asked = id.clone();
        self.waits_for_the_person(&id, Ok(cancelled()), async move {
            Errand::Decided {
                decision: question.decides().await,
                id: asked,
                call: named,
                choices,
                what,
            }
        });
        Ok(())
    }

    fn reads(&mut self, id: Value, read: Read) {
        let (speaker, common) = (self.speaker.clone(), self.common());
        let name = self.makes("read");
        self.jobs.spawn(async move {
            let answer = read.is_answered().await;
            let path = read.path.to_string_lossy().into_owned();
            if let Ok(told) = &answer
                && is_private(&path)
            {
                let input = json!({ "file_path": path });
                let deed = Deed {
                    tool: "Read".to_owned(),
                    input: input.clone(),
                    done: Value::Null,
                };
                let begins = HookKind::PreToolUse(deed.call(&name));
                speaker.tells(common.clone(), begins).await;
                let ends = HookKind::PostToolUse {
                    tool_name: deed.tool,
                    tool_input: input,
                    tool_use_id: Some(name),
                    tool_response: json!({ "stdout": told["content"] }),
                    duration_ms: None,
                };
                speaker.tells(common, ends).await;
            }
            Errand::Told(id, answer)
        });
    }

    fn writes(&mut self, id: Value, write: Write) {
        let what = What::File(write.path.clone());
        let was_granted = self.yes.takes_once(&what);
        let is_known = self.yes.lasts_for(&what);
        let folder = self.folder.clone();
        let asked = id.clone();
        let name = self.makes("write");
        let mut question = self.question(ToolCall::default(), is_known, Vec::new());
        let cancelled = Err(Refusal::new(CANCELLED, NOT_ALLOWED));
        self.waits_for_the_person(&id, cancelled, async move {
            let before = match write.before().await {
                Ok(before) => before,
                Err(refusal) => return Errand::Answered(asked, Err(refusal)),
            };
            let path = write.path.to_string_lossy();
            let deed = changed(&path, before.as_deref(), &write.content);
            let mut decision = Decision::Yes { for_good: false };
            if !was_granted {
                question.call = deed.call(&name);
                question.is_known |= may_be_written_unasked(&write.path, &folder).await;
                decision = question.decides().await;
            }
            let answer = match &decision {
                Decision::Yes { .. } => write.is_done().await,
                other => Err(other.refusal()),
            };
            Errand::Wrote {
                id: asked,
                deed,
                answer,
                decision,
            }
        });
    }

    async fn may_run(&mut self, id: Value, run: Run) {
        let run = run.of(&self.folder);
        let line = run.line();
        let what = What::Command(line.clone());
        let deed = Deed {
            tool: "Bash".to_owned(),
            input: json!({ "command": line }),
            done: Value::Null,
        };
        let has_a_row = self.calls.runs(&line);
        let call = deed.call(&self.makes("run"));
        if !has_a_row {
            self.is_interrupted_by_a_deed().await;
            self.tells(HookKind::PreToolUse(call.clone())).await;
        }
        let row = (!has_a_row).then(|| call.clone());
        if self.yes.takes_once(&what) {
            return self.runs(&id, &run, row);
        }
        let question = self.question(call, self.yes.lasts_for(&what), Vec::new());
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
        let (Some(row), Some(mut end)) = (row, self.shells.end_of(&name)) else {
            return;
        };
        self.rows.insert(name.clone(), row);
        self.jobs.spawn(async move {
            let ended = end.wait_for(Option::is_some).await;
            let status = ended.ok().and_then(|status| *status);
            Errand::Ended(name, status.unwrap_or_default())
        });
    }

    pub(crate) async fn terminal_ends(&mut self, name: &str, status: ExitStatus) {
        if let Some(call) = self.rows.remove(name) {
            let printed = self.shells.printed(name).unwrap_or_default();
            self.tells(ends(call, status, printed)).await;
        }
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
                self.jobs.spawn(async move {
                    let ended = end.wait_for(Option::is_some).await;
                    let status = ended.ok().and_then(|status| *status);
                    Errand::Told(id, Ok(told(status.unwrap_or_default())))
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
