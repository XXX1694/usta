use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ade_acp::{Begins, Over, Talk};
use ade_bridge::Bridge;
use ade_core::{
    BusEvent, BusRecv, BusSubscription, EventBus, EventId, Guest, PermissionDecision, SessionId,
    TaskSession, TraceEvent, TraceKind, TracePayload, UserReply,
};
use serde_json::Value;

pub const PATIENCE: Duration = Duration::from_secs(60);

pub struct Rig {
    pub bus: EventBus,
    pub session: TaskSession,
    pub folder: PathBuf,
    pub notes: PathBuf,
    pub seen: Vec<BusEvent>,
    heard: BusSubscription,
    bridge: Bridge,
    _home: tempfile::TempDir,
}

impl Rig {
    pub async fn stands() -> Self {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().canonicalize().unwrap().join("harbor");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("cart.rs"), "fn total() {}\n").unwrap();
        is_a_repository(&folder);
        let bus = EventBus::default();
        let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh");
        let bridge = bridge.await.unwrap();
        let heard = bus.subscribe();
        let guest = Guest::named("pretend", "Pretend").always_asking(true);
        let session = TaskSession::new("New session", "", &folder).with_guest(guest);
        bus.publish_session(session.clone());
        Self {
            notes: home.path().join("notes"),
            bus,
            session,
            folder,
            seen: Vec::new(),
            heard,
            bridge,
            _home: home,
        }
    }

    pub fn id(&self) -> SessionId {
        self.session.id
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
            conversation: conversation.map(str::to_owned),
            servers: Vec::new(),
        };
        Talk::begins(begins, self.bridge.speaker(self.id()))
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

    pub async fn card(&mut self) -> TraceEvent {
        self.until("a card", |event| match event {
            BusEvent::Trace(row) if row.awaits_user() => Some((**row).clone()),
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

    pub fn heard_by_the_agent(&self, method: &str) -> Vec<Value> {
        let notes = std::fs::read_to_string(&self.notes).unwrap_or_default();
        let lines = notes.lines().filter(|line| line.starts_with('{'));
        let lines = lines.map(|line| serde_json::from_str::<Value>(line).unwrap());
        lines.filter(|said| said["method"] == method).collect()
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
