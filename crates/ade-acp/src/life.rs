use std::collections::{HashMap, VecDeque};
use std::future::pending;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Common, HookKind, Speaker};
use ade_core::Can;
use serde_json::Value;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep_until};

use crate::able::Choice;
use crate::allow::Yes;
use crate::calls::Calls;
use crate::deed::{By, Deed};
use crate::lacks::Lacks;
use crate::link::{Link, Word};
use crate::process::Process;
use crate::requests::{Errand, Row};
use crate::shell::Shells;
use crate::speech::{Answer, Heard};
use crate::start::{NoStart, Opened, opens};
use crate::tale::Tale;
use crate::talk::{Begins, Order, Over, Stage};
use crate::turn::Turn;
use crate::watch::Watch;

pub(crate) const STOPS_WITHIN: Duration = Duration::from_secs(10);

pub(crate) struct Life {
    pub(crate) link: Link,
    pub(crate) speaker: Speaker,
    pub(crate) folder: PathBuf,
    pub(crate) conversation: String,
    pub(crate) calls: Calls,
    pub(crate) tale: Tale,
    pub(crate) turn: Option<Turn>,
    pub(crate) open: Vec<(Value, Answer)>,
    pub(crate) questions: JoinSet<Errand>,
    pub(crate) jobs: JoinSet<Errand>,
    pub(crate) checks: JoinSet<Errand>,
    pub(crate) yes: Yes,
    pub(crate) watch: Watch,
    pub(crate) shells: Shells,
    pub(crate) rows: HashMap<String, Row>,
    pub(crate) unseen: Vec<Deed>,
    pub(crate) made: u64,
    pub(crate) can: Can,
    pub(crate) chosen: HashMap<u64, Choice>,
    pub(crate) unsafe_modes: u8,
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
        prepares: impl Future<Output = Result<Begins, Lacks>>,
        speaker: Speaker,
        mut orders: mpsc::UnboundedReceiver<Order>,
        stage: &watch::Sender<Stage>,
    ) -> Over {
        let mut said_early = VecDeque::new();
        let prepared = tokio::select! {
            prepared = prepares => prepared,
            () = is_told_to_close(&mut orders, &mut said_early) => return Over::Closed,
        };
        let mut begins = match prepared {
            Ok(begins) => begins,
            Err(lacks) => return Over::Lacks(lacks),
        };
        let command = std::mem::replace(&mut begins.command, std::process::Command::new(""));
        let shells = Shells::with(&command, Arc::clone(&begins.notes));
        let (mut process, reads, writes) = match Process::begins(command) {
            Ok(begun) => begun,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Over::Lacks(Lacks::Program);
            }
            Err(error) => return Over::Lacks(Lacks::Unknown(error.to_string())),
        };
        if let Some(leader) = process.leader() {
            (begins.notes)(leader);
        }
        let (mut link, mut words) = Link::over(reads, writes);
        let opened = tokio::select! {
            opened = opens(&begins, &mut link, &mut words) => opened,
            () = is_told_to_close(&mut orders, &mut said_early) => return Over::Closed,
            () = process.is_gone() => Err(NoStart::IsGone),
        };
        let Opened { conversation, can } = match opened {
            Ok(opened) => opened,
            Err(no_start) => {
                link.hangs_up();
                let exit = process.leaves().await;
                return no_start.over(|| Lacks::left(&exit));
            }
        };
        let by = By {
            whose: begins.agent,
            at: begins.folder,
            titles_are_commands: begins.titles_are_commands,
        };
        let mut life = Self::stands(link, speaker, by, conversation, shells);
        life.waiting = said_early;
        life.is_history = begins.conversation.is_some();
        life.greets(begins.conversation.is_some()).await;
        life.can(can);
        stage.send_replace(Stage::Stands);
        if let Some(text) = life.waiting.pop_front() {
            life.is_told(text).await;
        }
        let left = life.talks(&mut orders, &mut words, &mut process).await;
        life.says_goodbye().await;
        life.ends(left, process).await
    }

    pub(crate) fn stands(
        link: Link,
        speaker: Speaker,
        by: By,
        conversation: String,
        shells: Shells,
    ) -> Self {
        Self {
            link,
            speaker,
            folder: by.at.clone(),
            calls: Calls::of(by),
            conversation,
            tale: Tale::default(),
            turn: None,
            open: Vec::new(),
            questions: JoinSet::new(),
            jobs: JoinSet::new(),
            checks: JoinSet::new(),
            yes: Yes::default(),
            watch: Watch::default(),
            shells,
            rows: HashMap::new(),
            unseen: Vec::new(),
            made: 0,
            can: Can::default(),
            chosen: HashMap::new(),
            unsafe_modes: 0,
            waiting: VecDeque::new(),
            brief: None,
            is_history: false,
        }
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
                    Some(Order::Chooses(setting, value)) => self.chooses(setting, value),
                    Some(Order::Stops) => self.stops(),
                },
                () = at(deadline) => return Some(Over::Deaf),
                () = at(due) => {
                    let piece = self.tale.flush();
                    self.passes_on(piece).await;
                }
                Some(done) = self.questions.join_next() => self.may_be_done(done.ok()).await,
                Some(done) = self.jobs.join_next() => self.may_be_done(done.ok()).await,
                Some(done) = self.checks.join_next() => self.may_be_done(done.ok()).await,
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
                } else {
                    self.is_chosen(number, &answer);
                }
            }
            Heard::Tells { method, about } if method == "session/update" => {
                if about.get("sessionId").and_then(Value::as_str) == Some(&self.conversation) {
                    self.is_updated(about.get("update").unwrap_or(&Value::Null))
                        .await;
                }
            }
            Heard::Tells { method, .. } => tracing::debug!(%method, "an agent told something else"),
            Heard::Asks { id, method, about } => self.is_asked(id, &method, about).await,
        }
    }

    async fn may_be_done(&mut self, errand: Option<Errand>) {
        if let Some(errand) = errand {
            self.is_done(errand).await;
        }
    }

    pub(crate) fn makes(&mut self, what: &str) -> String {
        self.made += 1;
        format!("{what}-{}", self.made)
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
            Some(Order::Chooses(..)) => {}
            Some(Order::Stops) => said_early.clear(),
        }
    }
}

pub(crate) fn context(told: &Value) -> Option<String> {
    let text = told.pointer("/hookSpecificOutput/additionalContext")?;
    text.as_str().map(str::to_owned)
}
