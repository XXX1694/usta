use std::future::ready;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_acp::{Begins, Over, Talk};
use ade_bridge::{Bridge, Speaker};
use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, EventId, Guest, PermissionDecision,
    ProjectId, QuestionAnswer, SessionId, TaskSession, TraceEvent, TraceKind, TracePayload,
    UserReply,
};
use chrono::{DateTime, Utc};
use serde_json::Value;

pub const PATIENCE: Duration = Duration::from_secs(60);

pub struct Rig {
    pub bus: EventBus,
    pub session: TaskSession,
    pub folder: PathBuf,
    pub notes: PathBuf,
    pub titles_are_commands: bool,
    pub seen: Vec<BusEvent>,
    last_turn: Option<DateTime<Utc>>,
    heard: BusSubscription,
    bridge: Bridge,
    pub home: tempfile::TempDir,
}

impl Rig {
    pub async fn stands() -> Self {
        let guest = Guest::named("pretend", "Pretend").always_asking(true);
        Self::with(|session| session.with_guest(guest)).await
    }

    pub async fn like_gemini() -> Self {
        let mut rig = Self::stands().await;
        rig.titles_are_commands = true;
        rig
    }

    pub async fn of_claude() -> Self {
        Self::with(|session| session).await
    }

    async fn with(whose: impl FnOnce(TaskSession) -> TaskSession) -> Self {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().canonicalize().unwrap().join("harbor");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("cart.rs"), "fn total() {}\n").unwrap();
        is_a_repository(&folder);
        let bus = EventBus::default();
        let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh");
        let bridge = bridge.await.unwrap();
        let heard = bus.subscribe();
        let session = whose(TaskSession::new("New session", "", &folder));
        bus.publish_session(session.clone());
        Self {
            notes: home.path().join("notes"),
            titles_are_commands: false,
            bus,
            session,
            folder,
            seen: Vec::new(),
            last_turn: None,
            heard,
            bridge,
            home,
        }
    }

    pub async fn belongs_to(&mut self, project: ProjectId) {
        self.session.project_id = Some(project);
        self.session.touch();
        self.session.updated_at += Duration::from_millis(5);
        self.bus.publish_session(self.session.clone());
        self.session_that("its project", |session| session.project_id == Some(project))
            .await;
    }

    pub fn id(&self) -> SessionId {
        self.session.id
    }

    pub fn speaker(&self) -> Speaker {
        self.bridge.speaker(self.id())
    }

    pub fn is_stopped_because(&self, reason: &str) {
        self.bridge.halts().stops(self.id(), reason);
    }

    pub fn talks(&self, manner: &str) -> Talk {
        self.goes_on(manner, None)
    }

    pub fn goes_on(&self, manner: &str, conversation: Option<&str>) -> Talk {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pretend-acp"));
        command.arg(manner).arg(&self.notes);
        self.runs(command, conversation)
    }

    pub fn runs(&self, command: Command, conversation: Option<&str>) -> Talk {
        let begins = Begins {
            agent: "pretend".to_owned(),
            command,
            folder: self.folder.clone(),
            titles_are_commands: self.titles_are_commands,
            conversation: conversation.map(str::to_owned),
            servers: Vec::new(),
            notes: Arc::new(|_| {}),
        };
        Talk::begins(ready(Ok(begins)), self.speaker())
    }

    pub async fn until<T>(
        &mut self,
        what: &str,
        mut is_it: impl FnMut(&BusEvent) -> Option<T>,
    ) -> T {
        let looks = async {
            loop {
                match self.heard.recv().await {
                    BusRecv::Event(event) => {
                        self.seen.push(event.clone());
                        if let Some(found) = is_it(&event) {
                            return found;
                        }
                    }
                    BusRecv::Lagged(count) => panic!("missed {count} events"),
                    BusRecv::Closed => panic!("the bus is closed"),
                }
            }
        };
        match tokio::time::timeout(PATIENCE, looks).await {
            Ok(found) => found,
            Err(_) => panic!("waited in vain for {what}: {:#?}", self.rows()),
        }
    }

    pub async fn session_that(
        &mut self,
        what: &str,
        is_it: impl Fn(&TaskSession) -> bool,
    ) -> TaskSession {
        self.until(what, |event| match event {
            BusEvent::Session(session) if is_it(session) => Some((**session).clone()),
            _ => None,
        })
        .await
    }

    pub async fn rests(&mut self) -> TaskSession {
        let before = self.last_turn;
        let rests = self
            .session_that("the end of the turn", |session| {
                let is_at_rest = matches!(
                    session.agent_status,
                    AgentStatus::Idle | AgentStatus::ReadyForReview
                );
                is_at_rest && session.turn_started_at > before
            })
            .await;
        self.last_turn = rests.turn_started_at;
        rests
    }

    pub async fn card(&mut self) -> TraceEvent {
        self.until("a card", |event| match event {
            BusEvent::Trace(row) if row.awaits_user() => Some((**row).clone()),
            _ => None,
        })
        .await
    }

    pub async fn row_that(
        &mut self,
        what: &str,
        is_it: impl Fn(&TraceEvent) -> bool,
    ) -> TraceEvent {
        if let Some(row) = self.rows().into_iter().find(&is_it) {
            return row;
        }
        self.until(what, |event| match event {
            BusEvent::Trace(row) if is_it(row) => Some((**row).clone()),
            _ => None,
        })
        .await
    }

    pub fn answers(&self, card: &TraceEvent, decision: PermissionDecision) {
        let TracePayload::Permission { request_id, .. } = &card.payload else {
            panic!("not a card: {card:?}");
        };
        self.bus.publish_reply(UserReply::Permission {
            session_id: self.id(),
            request_id: request_id.clone(),
            decision,
            reason: None,
        });
    }

    pub fn picks(&self, card: &TraceEvent, index: usize) {
        let TracePayload::Question { request_id, .. } = &card.payload else {
            panic!("not a question: {card:?}");
        };
        self.bus.publish_reply(UserReply::Question {
            session_id: self.id(),
            request_id: request_id.clone(),
            answer: QuestionAnswer::Chosen { index },
        });
    }

    pub fn rows_of(&self, kind: TraceKind) -> Vec<TraceEvent> {
        let mut rows = self.rows();
        rows.retain(|row| row.kind == kind);
        rows
    }

    pub fn rows(&self) -> Vec<TraceEvent> {
        let mut order: Vec<EventId> = Vec::new();
        let mut last = std::collections::HashMap::new();
        for event in &self.seen {
            if let BusEvent::Trace(row) = event
                && last.insert(row.id, (**row).clone()).is_none()
            {
                order.push(row.id);
            }
        }
        order.iter().map(|id| last[id].clone()).collect()
    }

    pub fn told(&self) -> Vec<(TraceKind, String)> {
        let rows = self.rows().into_iter();
        rows.map(|row| (row.kind, row.summary)).collect()
    }

    pub async fn until_the_agent_hears(&self, method: &str) {
        let hears = async {
            while self.heard_by_the_agent(method).is_empty() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        let heard = tokio::time::timeout(PATIENCE, hears).await;
        heard.expect("the agent is not told");
    }

    fn lines(&self) -> Vec<Value> {
        let notes = std::fs::read_to_string(&self.notes).unwrap_or_default();
        let lines = notes.lines().filter(|line| line.starts_with('{'));
        let whole = lines.filter_map(|line| serde_json::from_str(line).ok());
        whole.collect()
    }

    pub fn heard_by_the_agent_as(&self, key: &str) -> Vec<Value> {
        let results = self
            .lines()
            .into_iter()
            .map(|mut said| said["result"].take());
        let named = results.filter_map(|result| {
            let inside = result.get("outcome").and_then(|outcome| outcome.get(key));
            inside.or_else(|| result.get(key)).cloned()
        });
        named.collect()
    }

    pub fn heard_by_the_agent(&self, method: &str) -> Vec<Value> {
        let mut said = self.lines();
        said.retain(|said| said["method"] == method);
        said
    }
}

fn is_a_repository(folder: &Path) {
    let steps: [&[&str]; 5] = [
        &["init", "-q", "-b", "main"],
        &["config", "user.name", "Somebody"],
        &["config", "user.email", "somebody@example.com"],
        &["add", "."],
        &["commit", "-qm", "first"],
    ];
    for step in steps {
        let done = Command::new("git").current_dir(folder).args(step).output();
        assert!(done.unwrap().status.success(), "{step:?}");
    }
}

pub async fn over(talk: &Talk) -> Over {
    let over = tokio::time::timeout(PATIENCE, talk.is_over()).await;
    over.expect("the agent goes on")
}

pub fn is_alive(process: &str) -> bool {
    let looked = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", process])
        .output();
    let stat = String::from_utf8(looked.unwrap().stdout).unwrap();
    !stat.trim().is_empty() && !stat.trim().starts_with('Z')
}
