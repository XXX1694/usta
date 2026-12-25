use std::collections::VecDeque;
use std::future::pending;
use std::path::PathBuf;
use std::time::Duration;

use ade_bridge::{Common, HookKind, Speaker};
use serde_json::Value;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep_until};

use crate::asks::{Asked, Choice, cancelled, outcome};
use crate::calls::Calls;
use crate::lacks::Lacks;
use crate::link::{Link, Word};
use crate::process::Process;
use crate::speech::{BAD_WORDS, Heard, NOT_KNOWN, Refusal};
use crate::start::{NoStart, opens};
use crate::tale::Tale;
use crate::talk::{Begins, Order, Over, Stage};
use crate::turn::Turn;

const STOPS_WITHIN: Duration = Duration::from_secs(10);

pub(crate) enum Errand {
    Decided(Value, Vec<Choice>, Option<Value>),
    Checked(Option<Value>),
}

pub(crate) struct Life {
    pub(crate) link: Link,
    pub(crate) speaker: Speaker,
    pub(crate) folder: PathBuf,
    pub(crate) conversation: String,
    pub(crate) calls: Calls,
    pub(crate) tale: Tale,
    pub(crate) turn: Option<Turn>,
    pub(crate) open: Vec<Value>,
    pub(crate) errands: JoinSet<Errand>,
    pub(crate) checks: JoinSet<Errand>,
    pub(crate) waiting: VecDeque<String>,
    pub(crate) brief: Option<String>,
    pub(crate) is_history: bool,
}

async fn at(when: Option<Instant>) {
    match when {
        Some(when) => sleep_until(when).await,
        None => pending().await,
    }
}

impl Life {
    pub(crate) async fn lives(
        mut begins: Begins,
        speaker: Speaker,
        mut orders: mpsc::UnboundedReceiver<Order>,
        stage: &watch::Sender<Stage>,
    ) -> Over {
        let command = std::mem::replace(&mut begins.command, std::process::Command::new(""));
        let (mut process, reads, writes) = match Process::begins(command) {
            Ok(begun) => begun,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Over::Lacks(Lacks::Program);
            }
            Err(error) => return Over::Lacks(Lacks::Unknown(error.to_string())),
        };
        let (mut link, mut words) = Link::over(reads, writes);
        let mut said_early = VecDeque::new();
        let opened = tokio::select! {
            opened = opens(&begins, &mut link, &mut words) => opened,
            () = is_told_to_close(&mut orders, &mut said_early) => return Over::Closed,
            () = process.is_gone() => Err(NoStart::IsGone),
        };
        let conversation = match opened {
            Ok(conversation) => conversation,
            Err(no_start) => {
                link.hangs_up();
                let exit = process.leaves().await;
                return no_start.over(|| Lacks::left(&exit));
            }
        };
        let mut life = Self {
            link,
            speaker,
            calls: Calls::of(&begins.agent, &begins.folder),
            folder: begins.folder,
            conversation,
            tale: Tale::default(),
            turn: None,
            open: Vec::new(),
            errands: JoinSet::new(),
            checks: JoinSet::new(),
            waiting: said_early,
            brief: None,
            is_history: begins.conversation.is_some(),
        };
        life.greets(begins.conversation.is_some()).await;
        stage.send_replace(Stage::Stands);
        if let Some(text) = life.waiting.pop_front() {
            life.is_told(text).await;
        }
        let left = life.talks(&mut orders, &mut words, &mut process).await;
        life.says_goodbye().await;
        life.ends(left, process).await
    }

    pub(crate) fn common(&self) -> Common {
        Common {
            session_id: self.conversation.clone(),
            cwd: Some(self.folder.clone()),
            ..Common::default()
        }
    }

    pub(crate) async fn tells(&self, kind: HookKind) {
        self.speaker.tells(self.common(), kind).await;
    }

    async fn greets(&mut self, goes_on: bool) {
        let source = if goes_on { "resume" } else { "startup" };
        let source = source.to_owned();
        let kind = HookKind::SessionStart { source };
        self.tells(kind.clone()).await;
        let told = self.speaker.asks(self.common(), kind).await;
        self.brief = told.as_ref().and_then(context);
    }

    async fn talks(
        &mut self,
        orders: &mut mpsc::UnboundedReceiver<Order>,
        words: &mut mpsc::Receiver<Word>,
        process: &mut Process,
    ) -> Option<Over> {
        loop {
            let deadline = self.turn.as_ref().and_then(Turn::deadline);
            let due = self.tale.due();
            tokio::select! {
                biased;
                order = orders.recv() => match order {
                    None | Some(Order::Closes) => return Some(Over::Closed),
                    Some(Order::Says(text)) => self.is_told(text).await,
                    Some(Order::Stops) => self.stops(),
                },
                () = at(deadline) => return Some(Over::Deaf),
                () = at(due) => {
                    let piece = self.tale.flush();
                    self.passes_on(piece).await;
                }
                Some(done) = self.errands.join_next() => {
                    if let Ok(Errand::Decided(id, choices, decision)) = done {
                        self.is_decided(&id, &choices, decision.as_ref());
                    }
                }
                Some(done) = self.checks.join_next() => {
                    if let Ok(Errand::Checked(verdict)) = done {
                        self.is_checked(verdict.as_ref()).await;
                    }
                }
                () = process.is_gone() => return None,
                word = words.recv() => match word {
                    None => return None,
                    Some(Word::Babbles) => return Some(Over::Lacks(Lacks::Acp)),
                    Some(Word::Heard(heard)) => self.hears(heard).await,
                },
            }
        }
    }

    async fn hears(&mut self, heard: Heard) {
        match heard {
            Heard::Answers { number, answer } => {
                if self.turn.as_ref().is_some_and(|turn| turn.is(number)) {
                    self.turn_is_over(answer).await;
                }
            }
            Heard::Tells { method, about } if method == "session/update" => {
                if about.get("sessionId").and_then(Value::as_str) == Some(&self.conversation) {
                    self.is_updated(about.get("update").unwrap_or(&Value::Null))
                        .await;
                }
            }
            Heard::Tells { method, .. } => tracing::debug!(%method, "an agent told something else"),
            Heard::Asks { id, method, about } if method == "session/request_permission" => {
                match serde_json::from_value::<Asked>(about) {
                    Ok(asked) if asked.session_id == self.conversation => {
                        self.is_asked(id, asked).await;
                    }
                    _ => self.link.answers(&id, Ok(cancelled())),
                }
            }
            Heard::Asks { id, method, .. } => {
                let refusal = Refusal::new(NOT_KNOWN, format!("Usta does not know {method}"));
                self.link.answers(&id, Err(refusal));
            }
        }
    }

    async fn is_asked(&mut self, id: Value, asked: Asked) {
        let choices = asked.choices();
        let piece = self.tale.ends();
        self.passes_on(piece).await;
        let (told, deed) = self.calls.asks(asked.tool_call);
        for kind in told {
            self.tells(kind).await;
        }
        let Some(deed) = deed else {
            let refusal = Refusal::new(BAD_WORDS, "a request without a call");
            return self.link.answers(&id, Err(refusal));
        };
        self.open.push(id.clone());
        let (speaker, common) = (self.speaker.clone(), self.common());
        self.errands.spawn(async move {
            let kind = HookKind::PermissionRequest {
                tool_name: deed.tool,
                tool_input: deed.input,
                permission_suggestions: Vec::new(),
            };
            let decision = speaker.asks(common, kind).await;
            Errand::Decided(id, choices, decision)
        });
    }

    fn is_decided(&mut self, id: &Value, choices: &[Choice], decision: Option<&Value>) {
        let before = self.open.len();
        self.open.retain(|open| open != id);
        if self.open.len() < before {
            self.link.answers(id, Ok(outcome(choices, decision)));
        }
    }

    pub(crate) fn lets_go_of_questions(&mut self) {
        self.errands.abort_all();
        for id in std::mem::take(&mut self.open) {
            self.link.answers(&id, Ok(cancelled()));
        }
    }

    fn stops(&mut self) {
        self.waiting.clear();
        self.checks.abort_all();
        if let Some(turn) = &mut self.turn {
            turn.ends_by(Instant::now() + STOPS_WITHIN);
            let whose = serde_json::json!({ "sessionId": self.conversation });
            self.link.tells("session/cancel", &whose);
            self.lets_go_of_questions();
        }
    }

    async fn says_goodbye(&mut self) {
        self.lets_go_of_questions();
        self.checks.abort_all();
        let piece = self.tale.ends();
        self.passes_on(piece).await;
        let reason = "other".to_owned();
        self.tells(HookKind::SessionEnd { reason }).await;
    }

    async fn ends(mut self, over: Option<Over>, mut process: Process) -> Over {
        self.link.hangs_up();
        if over == Some(Over::Deaf) {
            process.kills();
        }
        let exit = process.leaves().await;
        over.unwrap_or(Over::Fell(exit))
    }
}

async fn is_told_to_close(
    orders: &mut mpsc::UnboundedReceiver<Order>,
    said_early: &mut VecDeque<String>,
) {
    loop {
        match orders.recv().await {
            None | Some(Order::Closes) => return,
            Some(Order::Says(text)) => said_early.push_back(text),
            Some(Order::Stops) => said_early.clear(),
        }
    }
}

pub(crate) fn context(told: &Value) -> Option<String> {
    let text = told.pointer("/hookSpecificOutput/additionalContext")?;
    text.as_str().map(str::to_owned)
}
