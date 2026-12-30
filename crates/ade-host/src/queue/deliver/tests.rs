use std::path::{Path, PathBuf};
use std::time::Instant;

use ade_core::{ProjectId, QueueAsk, QueueDo, QueueDraft, QueuedTask, Stage, TraceEvent};
use ade_terminal::{Command, SpawnOptions};
use serde_json::json;

use super::*;
use crate::wire::Spawn;

const SOON: Duration = Duration::from_secs(60);
const TEXT: &str = "Fix the rounding\nand say why";
const PASTED: &str = "\u{1b}[200~Fix the rounding\nand say why\u{1b}[201~\r";

struct Rig {
    folder: tempfile::TempDir,
    desk: Desk,
    session: TaskSession,
    terminal: TerminalId,
    send: QueueSend,
    words: OwnWords,
}

fn written(file: &Path) -> String {
    std::fs::read_to_string(file).unwrap_or_default()
}

async fn until(what: &str, is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < SOON, "waited in vain for {what}");
        sleep(Duration::from_millis(20)).await;
    }
}

impl Rig {
    async fn with(screen: &str, patience: Duration) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let heard = folder.path().join("heard");
        let script = format!(
            "stty -icanon -echo -icrnl; printf '\\033[?2004h{screen}'; cat > '{}'",
            heard.display()
        );
        let store = Store::open(&folder.path().join("usta.db")).unwrap();
        let task = QueuedTask::new(QueueDraft::new(ProjectId::new(), TEXT), 1, time::now());
        let request = QueueAsk::new(QueueDo::StopAll).request;
        store.put_in_the_queue(&task, request).unwrap();
        let desk = Desk {
            store: Arc::new(store),
            bus: EventBus::default(),
            seats: Arc::default(),
            patience,
        };
        let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", &script]));
        let terminal = TerminalId::new();
        let spawn = Spawn::of(terminal, None, &options);
        desk.seats.begins(&spawn, None).unwrap();
        until("the agent to stand", || heard.exists()).await;
        let mut session = TaskSession::new("Rounding", "", "/work/shop");
        session.transcript = Some(folder.path().join("talk.jsonl"));
        let send = task.send(SendWhy::Task, 1, time::now()).unwrap();
        Self {
            folder,
            desk,
            session,
            terminal,
            send,
            words: OwnWords::of_a_task(&task, Path::new("")),
        }
    }

    fn heard(&self) -> PathBuf {
        self.folder.path().join("heard")
    }

    fn says_the_hook(&self, words: &str) {
        let row = TraceEvent::new(
            self.session.id,
            Stage::Direct,
            "claude",
            TraceKind::Prompt,
            "Fix",
        );
        let payload = TracePayload::Text {
            text: words.to_owned(),
        };
        self.desk.bus.publish_trace(row.with_payload(payload));
    }

    fn says_the_transcript(&self, words: &str) {
        let line = json!({
            "type": "user",
            "timestamp": time::now().to_rfc3339(),
            "message": { "role": "user", "content": words },
        });
        let talk = self.session.transcript.as_ref().unwrap();
        std::fs::write(talk, format!("{line}\n")).unwrap();
    }

    async fn delivers(&self) -> Delivered {
        let send = self.send.clone();
        let sent = self
            .desk
            .delivers(send, &self.words, self.terminal, &self.session);
        sent.await
    }

    fn state(&self) -> Option<SendState> {
        let known = self.desk.store.send(&self.send.key).unwrap();
        known.map(|send| send.state)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_is_typed_once_however_often_it_is_asked_for() {
    let rig = Rig::with("ready", SOON).await;
    let answers = async {
        let heard = rig.heard();
        until("the whole text", || written(&heard).ends_with('\r')).await;
        assert_eq!(rig.state(), Some(SendState::Typed), "written down before");
        rig.says_the_hook("something else");
        rig.says_the_hook("Fix the rounding and   say why");
    };
    let (delivered, ()) = tokio::join!(rig.delivers(), answers);
    assert!(matches!(delivered, Delivered::Heard(_)));
    assert_eq!(rig.state(), Some(SendState::Heard));
    assert!(matches!(rig.delivers().await, Delivered::Before(_)));
    assert_eq!(written(&rig.heard()), PASTED, "not one byte more");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_hook_did_not_say_is_looked_for_in_the_conversation() {
    let rig = Rig::with("ready", Duration::from_millis(400)).await;
    let answers = async {
        let heard = rig.heard();
        until("the whole text", || written(&heard).ends_with('\r')).await;
        rig.says_the_transcript(TEXT);
    };
    let (delivered, ()) = tokio::join!(rig.delivers(), answers);
    assert!(matches!(delivered, Delivered::Heard(_)));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_with_a_key_is_heard_although_the_key_is_hidden() {
    let mut rig = Rig::with("ready", SOON).await;
    let words = format!("sign in with ghp_{}", "a1B2".repeat(9));
    let draft = QueueDraft::new(ProjectId::new(), words.as_str());
    rig.words = OwnWords::of_a_task(&QueuedTask::new(draft, 1, time::now()), Path::new(""));
    let answers = async {
        let heard = rig.heard();
        until("the whole text", || written(&heard).ends_with('\r')).await;
        rig.says_the_hook(&words);
    };
    let (delivered, ()) = tokio::join!(rig.delivers(), answers);
    assert!(matches!(delivered, Delivered::Heard(_)));
}

#[tokio::test(flavor = "multi_thread")]
async fn nobody_waits_for_an_answer_of_an_agent_that_is_gone() {
    let rig = Rig::with("ready", SOON).await;
    let leaves = async {
        let heard = rig.heard();
        until("the whole text", || written(&heard).ends_with('\r')).await;
        rig.desk.seats.ends(rig.terminal);
    };
    let begun = Instant::now();
    let (delivered, ()) = tokio::join!(rig.delivers(), leaves);
    assert_eq!(delivered, Delivered::NotHeard);
    assert!(begun.elapsed() < SOON / 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_nobody_heard_may_be_tried_again_unless_the_conversation_has_it() {
    let rig = Rig::with("ready", Duration::from_millis(300)).await;
    assert_eq!(rig.delivers().await, Delivered::NotHeard);
    assert_eq!(rig.state(), Some(SendState::Typed));
    assert_eq!(rig.delivers().await, Delivered::NotHeard);
    assert_eq!(written(&rig.heard()), PASTED.repeat(2));
    rig.says_the_transcript(TEXT);
    assert!(matches!(rig.delivers().await, Delivered::Heard(_)));
    assert_eq!(written(&rig.heard()), PASTED.repeat(2), "nothing is typed");
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_typed_into_a_menu_or_into_a_turn() {
    let menu = "Do you trust this folder?\\r\\n\\r\\n❯ 1. Yes\\r\\n  2. No\\r\\n\\r\\nEnter to confirm · Esc to cancel";
    let rig = Rig::with(menu, SOON).await;
    assert_eq!(rig.delivers().await, Delivered::NotFree);
    let mut rig = Rig::with("ready", SOON).await;
    for status in [AgentStatus::Working, AgentStatus::NeedsYou] {
        rig.session.agent_status = status;
        assert_eq!(rig.delivers().await, Delivered::NotFree);
    }
    assert_eq!(rig.state(), None);
    assert_eq!(written(&rig.heard()), "");
}
