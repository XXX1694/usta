use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_core::{
    AgentStatus, BusEvent, Cause, Guest, GuestStart, GuestTrouble, GuestWish, TaskSession,
    TraceKind, WindowId, wire,
};
use ade_host::Letters;
use ade_host::wire::{LedgerIs, ToHost, ToWindow};

use crate::link::{links, until};
use crate::window::{Room, Window};

const AGENT: &str = r#"#!/bin/sh
echo $$ >> pids
number() { printf '%s' "$1" | sed 's/.*"id":\([0-9]*\).*/\1/'; }
says() { printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"; }
tells() {
  printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":%s}}\n' "$1"
}
while IFS= read -r line; do
  case "$line" in
  *'"method":"initialize"'*) says "$(number "$line")" '{"protocolVersion":1,"agentCapabilities":{}}' ;;
  *'"method":"session/new"'*) says "$(number "$line")" '{"sessionId":"s1"}' ;;
  *'"method":"session/prompt"'*)
    case "$line" in
    *leave*) exit 5 ;;
    *long*)
      sleep 300 &
      echo $! >> pids
      touch begun
      while [ ! -e go-on ]; do sleep 0.05; done
      ;;
    esac
    tells '{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"It is done"}}'
    touch said
    says "$(number "$line")" '{"stopReason":"end_turn"}'
    ;;
  esac
done
"#;

struct Yard {
    room: Room,
    folder: PathBuf,
    letters: Letters,
    window: Window,
}

fn is_a_repository(folder: &Path) {
    let steps: [&[&str]; 4] = [
        &["init", "-q", "-b", "main"],
        &["config", "user.name", "Somebody"],
        &["config", "user.email", "somebody@example.com"],
        &["commit", "-q", "--allow-empty", "-m", "first"],
    ];
    for step in steps {
        let done = Command::new("git").current_dir(folder).args(step).output();
        assert!(done.unwrap().status.success(), "{step:?}");
    }
}

impl Yard {
    async fn opens() -> Self {
        let room = Room::keeping();
        let folder = room.folder.path().canonicalize().unwrap().join("harbor");
        std::fs::create_dir(&folder).unwrap();
        is_a_repository(&folder);
        let agent = folder.join("agent");
        std::fs::write(&agent, AGENT).unwrap();
        std::fs::set_permissions(&agent, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut window = Window::opens(&room).await;
        if window.welcome.ledger != LedgerIs::Open {
            while !matches!(window.hears().await, ToWindow::Ledger(LedgerIs::Open)) {}
        }
        Self {
            room,
            folder,
            letters: Letters::default(),
            window,
        }
    }

    async fn tells(&mut self, event: BusEvent) {
        let letter = self.letters.writes(&event).unwrap();
        self.window.says(letter).await;
    }

    async fn wishes(&mut self, session: &TaskSession, wish: GuestWish) {
        let ask = ade_core::GuestAsk {
            session: session.id,
            wish,
        };
        self.tells(BusEvent::Guest(ask.into())).await;
    }

    async fn begins(&mut self) -> TaskSession {
        let line = self.folder.join("agent").display().to_string();
        let guest = Guest::named("own-pretend", "Pretend").run_by(line);
        let session = TaskSession::new("New session", "", &self.folder).with_guest(guest);
        self.tells(BusEvent::Session(session.clone().into())).await;
        self.starts(&session).await;
        session
    }

    async fn starts(&mut self, session: &TaskSession) {
        let guest = session.guest.clone().unwrap();
        let start = GuestStart {
            guest,
            folder: self.folder.clone(),
            shell: "/bin/sh".into(),
            conversation: None,
            tools: None,
            env: Vec::new(),
        };
        self.wishes(session, GuestWish::Begin(Box::new(start)))
            .await;
    }

    async fn until<T>(&mut self, mut is_it: impl FnMut(BusEvent) -> Option<T>) -> T {
        loop {
            if let ToWindow::Event(written) = self.window.hears().await
                && let Some(found) = is_it(wire::read(&written).unwrap())
            {
                return found;
            }
        }
    }

    async fn session_that(&mut self, is_it: impl Fn(&TaskSession) -> bool) -> TaskSession {
        self.until(|event| match event {
            BusEvent::Session(session) if is_it(&session) => Some((*session).clone()),
            _ => None,
        })
        .await
    }

    async fn exists(&self, name: &str) {
        let file = self.folder.join(name);
        let comes = async {
            while !file.exists() {
                tokio::time::sleep(std::time::Duration::from_millis(30)).await;
            }
        };
        let came = tokio::time::timeout(crate::window::PATIENCE, comes).await;
        came.unwrap_or_else(|_| panic!("no {name}"));
    }

    fn processes(&self) -> Vec<String> {
        let told = std::fs::read_to_string(self.folder.join("pids")).unwrap();
        told.lines().map(str::to_owned).collect()
    }
}

fn is_alive(process: &str) -> bool {
    let looked = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", process])
        .output();
    let stat = String::from_utf8(looked.unwrap().stdout).unwrap();
    !stat.trim().is_empty() && !stat.trim().starts_with('Z')
}

async fn are_gone(processes: &[String]) {
    let gone = async {
        while processes.iter().any(|process| is_alive(process)) {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    };
    let gone = tokio::time::timeout(crate::window::PATIENCE, gone).await;
    gone.expect("something of the agent is left");
}

#[tokio::test]
async fn an_agent_of_the_host_goes_on_when_its_window_is_gone() {
    let mut yard = Yard::opens().await;
    let session = yard.begins().await;
    yard.wishes(&session, GuestWish::Say("a long one".to_owned()))
        .await;
    yard.exists("begun").await;
    yard.window = Window::opens(&yard.room).await;
    yard.letters = Letters::default();
    std::fs::write(yard.folder.join("go-on"), "").unwrap();
    yard.exists("said").await;
    yard.window.says(ToHost::TellTheLiving).await;
    let rests = yard
        .session_that(|known| {
            known.id == session.id && known.activity.as_deref() == Some("It is done")
        })
        .await;
    assert_eq!(rests.agent_session.as_deref(), Some("s1"));
    let store = ade_core::Store::open(&yard.room.folder.path().join("usta.db")).unwrap();
    let kept = async {
        loop {
            let rows = store.trace_events(session.id).unwrap();
            if rows.iter().any(|row| row.kind == TraceKind::Message) {
                return rows;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    };
    let rows = tokio::time::timeout(crate::window::PATIENCE, kept).await;
    let kinds: Vec<TraceKind> = rows.unwrap().iter().map(|row| row.kind).collect();
    assert_eq!(kinds, [TraceKind::Prompt, TraceKind::Message]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_counts_an_agent_without_a_terminal_until_it_leaves() {
    let mut yard = Yard::opens().await;
    let session = yard.begins().await;
    yard.exists("pids").await;
    let link = links(&yard.room, WindowId::new());
    until("the next window to know", || link.living() == Some(1)).await;
    assert!(link.there().is_empty(), "it has no terminal");
    yard.wishes(&session, GuestWish::Close).await;
    until("it to be gone", || link.living() == Some(0)).await;
    yard.starts(&session).await;
    until("it to be back", || link.living() == Some(1)).await;
}

#[tokio::test]
async fn an_agent_that_leaves_says_so_and_leaves_nobody() {
    let mut yard = Yard::opens().await;
    let session = yard.begins().await;
    yard.wishes(&session, GuestWish::Say("leave".to_owned()))
        .await;
    let ended = yard
        .session_that(|known| known.agent_status == AgentStatus::Failed)
        .await;
    let trouble = ended.trouble.unwrap();
    let closed = GuestTrouble::Closed { code: Some(5) };
    assert_eq!(trouble.cause, Cause::Guest(closed));
    are_gone(&yard.processes()).await;
}

#[tokio::test]
async fn an_agent_that_is_closed_takes_its_children_along() {
    let mut yard = Yard::opens().await;
    let session = yard.begins().await;
    yard.wishes(&session, GuestWish::Say("a long one".to_owned()))
        .await;
    yard.exists("begun").await;
    let processes = yard.processes();
    assert_eq!(processes.len(), 2);
    yard.wishes(&session, GuestWish::Close).await;
    let ended = yard
        .session_that(|known| known.agent_status == AgentStatus::Done)
        .await;
    assert_eq!(ended.trouble, None);
    are_gone(&processes).await;
}

#[tokio::test]
async fn who_is_called_back_while_it_leaves_comes_back() {
    let mut yard = Yard::opens().await;
    let session = yard.begins().await;
    yard.wishes(&session, GuestWish::Say("a long one".to_owned()))
        .await;
    yard.exists("begun").await;
    let before = yard.processes();
    yard.wishes(&session, GuestWish::Close).await;
    yard.starts(&session).await;
    let comes = async {
        while yard.processes().len() == before.len() {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    };
    tokio::time::timeout(crate::window::PATIENCE, comes)
        .await
        .unwrap();
    are_gone(&before).await;
    yard.wishes(&session, GuestWish::Say("a short one".to_owned()))
        .await;
    yard.session_that(|known| known.activity.as_deref() == Some("It is done"))
        .await;
}

#[tokio::test]
async fn what_the_agent_lacks_is_told_as_a_reason() {
    let mut yard = Yard::opens().await;
    std::fs::remove_file(yard.folder.join("agent")).unwrap();
    yard.begins().await;
    let ended = yard
        .session_that(|known| known.agent_status == AgentStatus::Failed)
        .await;
    assert_eq!(
        ended.trouble.unwrap().cause,
        Cause::Guest(GuestTrouble::Program)
    );
}
