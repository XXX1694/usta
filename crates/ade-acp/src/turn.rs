use ade_bridge::{Cost, HookKind, StatusLine, ToolCall, Usage as Used, Window};
use ade_core::Can;
use serde_json::{Value, json};
use tokio::time::Instant;

use crate::calls::{Told, is_long, terminal_in};
use crate::life::{Life, context};
use crate::pictures;
use crate::requests::Errand;
use crate::said::{Call, Chunk, Update, Usage, seen, seen_line, update, word};
use crate::speech::{Answer, Refusal, WANTS_A_SIGN_IN};
use crate::tale::{Piece, Voice};
use crate::talk::Said;

const DOLLARS: &str = "USD";
const PLAN: &str = "TodoWrite";

pub(crate) struct Turn {
    number: u64,
    deadline: Option<Instant>,
}

impl Turn {
    pub(crate) fn is(&self, number: u64) -> bool {
        self.number == number
    }

    pub(crate) fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    pub(crate) fn ends_by(&mut self, when: Instant) {
        self.deadline.get_or_insert(when);
    }
}

fn plan(entries: &[Value]) -> Value {
    let todos = entries.iter().filter_map(|entry| {
        let content = seen_line(word(entry, "content")?);
        Some(json!({ "content": content, "status": entry.get("status") }))
    });
    json!({ "todos": todos.collect::<Vec<Value>>() })
}

fn standing(usage: &Usage) -> StatusLine {
    let cost = usage.cost.as_ref();
    let cost = cost.filter(|cost| cost.currency.eq_ignore_ascii_case(DOLLARS));
    StatusLine {
        context_window: Some(Window {
            context_window_size: Some(usage.size),
            used_percentage: None,
            current_usage: Some(Used {
                input_tokens: usage.used,
                ..Used::default()
            }),
        }),
        cost: cost.map(|cost| Cost {
            total_cost_usd: Some(cost.amount),
        }),
        ..StatusLine::default()
    }
}

fn written(text: String) -> Value {
    json!({ "type": "text", "text": text })
}

impl Life {
    pub(crate) async fn is_told(&mut self, said: Said) {
        if self.turn.is_some() {
            self.waiting.push_back(said);
            return;
        }
        let Said { text, pictures } = said;
        self.checks.abort_all();
        self.is_history = false;
        self.watch.is_alarmed = false;
        let asks = || HookKind::UserPromptSubmit {
            prompt: text.clone(),
        };
        self.tells(asks()).await;
        let told = self.speaker.asks(self.common(), asks()).await;
        let facts = [self.brief.take(), told.as_ref().and_then(context)];
        let texts = facts.into_iter().flatten().chain([text]);
        let mut blocks = match self.can.takes_pictures {
            true => pictures::blocks(&pictures).await,
            false => Vec::new(),
        };
        blocks.extend(texts.map(written));
        self.prompts(blocks);
    }

    fn prompts(&mut self, prompt: Vec<Value>) {
        let about = json!({ "sessionId": self.conversation, "prompt": prompt });
        self.turn = Some(Turn {
            number: self.link.asks("session/prompt", &about),
            deadline: None,
        });
    }

    pub(crate) async fn turn_is_over(&mut self, answer: Answer) {
        let last = self.tale.last_words();
        let piece = self.tale.ends();
        self.passes_on(piece).await;
        self.turn = None;
        self.tells_what_no_call_told().await;
        self.calls.turn_is_over();
        self.yes.turn_is_over();
        self.speaker.takes_back();
        self.watch.turn_is_over();
        self.shells.turn_is_over();
        self.lets_go_of_questions();
        let reason = answer.as_ref().map(|answer| word(answer, "stopReason"));
        match reason {
            Ok(Some("end_turn") | None) => self.rests(last),
            Ok(Some("cancelled")) => self.tells(HookKind::Interrupt).await,
            Ok(Some(reason)) => self.fails(reason, reason).await,
            Err(refusal) => self.is_refused(refusal).await,
        }
        if let Some(text) = self.waiting.pop_front() {
            self.is_told(text).await;
        }
    }

    fn rests(&mut self, last: Option<String>) {
        if !self.waiting.is_empty() {
            return;
        }
        let (speaker, common) = (self.speaker.clone(), self.common());
        self.checks.spawn(async move {
            let kind = HookKind::Stop {
                last_assistant_message: last,
                stop_hook_active: false,
                background_tasks: Vec::new(),
            };
            Errand::Checked(speaker.asks(common, kind).await)
        });
    }

    pub(crate) async fn is_checked(&mut self, verdict: Option<&Value>) {
        let blocks = verdict.filter(|verdict| word(verdict, "decision") == Some("block"));
        let reason = blocks.and_then(|verdict| word(verdict, "reason"));
        if let Some(reason) = reason.filter(|_| self.turn.is_none()) {
            self.prompts(vec![written(reason.to_owned())]);
        }
    }

    async fn is_refused(&self, refusal: &Refusal) {
        let code = match refusal.code {
            WANTS_A_SIGN_IN => "authentication_failed",
            _ => "unknown",
        };
        self.fails(code, &refusal.said).await;
    }

    async fn fails(&self, reason: &str, said: &str) {
        let code = match reason {
            "max_tokens" => "max_output_tokens",
            "refusal" => "invalid_request",
            other => other,
        };
        self.tells(HookKind::StopFailure {
            error: code.into(),
            error_details: seen(said).into(),
            last_assistant_message: None,
        })
        .await;
    }

    pub(crate) async fn is_updated(&mut self, said: &Value) {
        match update(said) {
            Update::Uses(usage) if usage.size > 0 => {
                let status = standing(&usage);
                self.can(Can {
                    tells_its_room: true,
                    tells_its_price: status.cost.is_some(),
                    ..Can::default()
                });
                self.speaker.stands(status);
            }
            Update::Can(can) => self.can(*can),
            Update::StandsIn(mode) => self.stands_in_mode(&mode),
            Update::IsCalled(title) => self.speaker.stands(StatusLine {
                session_name: Some(title),
                ..StatusLine::default()
            }),
            _ if self.is_history => {}
            Update::Plans(entries) if self.turn.is_some() => self.plans(&entries).await,
            Update::Says(chunk) => self.speaks(Voice::Aloud, chunk).await,
            Update::Thinks(chunk) if self.turn.is_some() => {
                self.speaks(Voice::Inside, chunk).await;
            }
            Update::Calls(call) => self.does(*call).await,
            Update::Notes(text) => {
                let message = None;
                self.is_interrupted_by_a_deed().await;
                self.speaks(Voice::Aloud, Chunk { message, text }).await;
                self.is_interrupted_by_a_deed().await;
            }
            Update::Compacts { is_over } => {
                let trigger = "auto".to_owned();
                self.tells(match is_over {
                    true => HookKind::PostCompact,
                    false => HookKind::PreCompact { trigger },
                })
                .await;
            }
            Update::Unknown(kind) => tracing::debug!(%kind, "an agent told of something unknown"),
            Update::Thinks(_) | Update::Uses(_) | Update::Plans(_) => {}
        }
    }

    async fn plans(&mut self, entries: &[Value]) {
        self.can(Can {
            plans: true,
            ..Can::default()
        });
        let (tool_name, tool_input) = (PLAN.to_owned(), plan(entries));
        self.tells(HookKind::PreToolUse(ToolCall {
            tool_name: tool_name.clone(),
            tool_input: tool_input.clone(),
            tool_use_id: None,
            named: None,
        }))
        .await;
        self.tells(HookKind::PostToolUse {
            tool_name,
            tool_input,
            tool_use_id: None,
            tool_response: Value::Null,
            duration_ms: None,
        })
        .await;
    }

    async fn speaks(&mut self, voice: Voice, chunk: Chunk) {
        let before = self.tale.takes(voice, chunk);
        self.passes_on(before).await;
    }

    pub(crate) async fn is_interrupted_by_a_deed(&mut self) {
        let piece = self.tale.ends();
        self.passes_on(piece).await;
    }

    pub(crate) async fn passes_on(&mut self, piece: Option<Piece>) {
        let Some(piece) = piece else {
            return;
        };
        match piece.voice {
            Voice::Inside => self.speaker.thinks(&piece.message, &piece.whole),
            Voice::Aloud => {
                self.tells(HookKind::MessageDisplay {
                    turn_id: String::new(),
                    message_id: piece.message,
                    index: piece.index,
                    last: false,
                    delta: piece.fresh,
                })
                .await;
            }
        }
    }

    async fn does(&mut self, mut call: Call) {
        if let Some(name) = terminal_in(&call).map(str::to_owned) {
            if self.rows.contains_key(&name) {
                return self.calls.is_not_told(&call.tool_call_id);
            }
            if let Some(printed) = self.shells.printed(&name) {
                let shown = json!({ "content": { "type": "text", "text": printed } });
                call.content.get_or_insert_default().push(shown);
            }
        }
        let told = match is_long(&call) {
            false => self.calls.takes(call),
            true => self.reads_at_length(call).await,
        };
        if !told.kinds.is_empty() {
            self.is_interrupted_by_a_deed().await;
        }
        for kind in told.kinds {
            self.tells(kind).await;
        }
        if let Some(now) = told.now {
            self.notices(now).await;
        }
        if self.turn.is_none() && !self.calls.is_anything_open() {
            self.rests(None);
        }
    }

    async fn reads_at_length(&mut self, call: Call) -> Told {
        let empty = self.calls.anew();
        let mut calls = std::mem::replace(&mut self.calls, empty);
        let read = tokio::task::spawn_blocking(move || {
            let told = calls.takes(call);
            (calls, told)
        });
        match read.await {
            Ok((calls, told)) => {
                self.calls = calls;
                told
            }
            Err(error) => {
                tracing::error!(%error, "a change of an agent could not be read");
                Told::default()
            }
        }
    }
}
