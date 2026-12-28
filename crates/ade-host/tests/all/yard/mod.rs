use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Instant;

use ade_bridge::Forwarder;
use ade_core::{
    AgentKind, BusEvent, PermissionDecision, Project, QueueAsk, QueueDo, QueueDraft, QueueStep,
    QueueTaskId, QueuedTask, SessionId, Store, StoreAsk, TaskSession, TerminalId, TraceEvent,
    TracePayload, Unsent, UserReply, VariantGroup, WindowId,
};
use ade_forge::Doors;
use ade_host::Letters;
use ade_host::launch::{From, Kit, NightPhone};
use ade_host::wire::{LedgerIs, Outfit, Spawn, ToHost, ToWindow};
use ade_terminal::SpawnOptions;

use crate::house::House;
use crate::window::{PATIENCE, Window};

const SHELL: &str = "#!/bin/sh\nexec /bin/sh -c \"$4\"\n";
const AGENT: &str = r#"#!/bin/sh
hook() {
  echo "$(date +%S) $2 is said" >> '@ROOT@/said'
  printf '{"hook_event_name":"%s","session_id":"c0de-%s","cwd":"%s","permission_mode":"default"%s}' "$2" "$USTA_SESSION" "$PWD" "$3" |
    '@HOOK@' "$1" "$2"
  echo "$(date +%S) $2 is answered" >> '@ROOT@/said'
}
once() {
  [ ! -e "@ROOT@/once-$USTA_SESSION" ] && : > "@ROOT@/once-$USTA_SESSION"
}
fails() {
  hook notify StopFailure ",\"error\":\"$1\",\"last_assistant_message\":\"$2\""
}
menu() {
  printf '\r\nWhat do you want to do?\r\n\r\n❯ 1. Stop and wait for the limit to reset\r\n  2. Upgrade your plan\r\n\r\nEnter to confirm · Esc to cancel'
  stty -icanon min 1
  dd bs=1 count=1 > /dev/null 2>&1
  stty icanon
  printf '\033[2J\033[Hready\r\n'
}
plan() {
  printf '{"session_id":"c0de-%s","rate_limits":{"five_hour":{"used_percentage":%s,"resets_at":%s}}}' "$USTA_SESSION" "$1" "$(($(date +%s) + ${2:-7200}))" |
    '@HOOK@' status > /dev/null
}
costs() {
  printf '{"session_id":"c0de-%s","cost":{"total_cost_usd":%s}}' "$USTA_SESSION" "$1" | '@HOOK@' status > /dev/null
}
stty -echo
printf '\033[?2004h'
echo "$PWD $*" >> '@ROOT@/started'
hook notify SessionStart ',"source":"startup"'
echo ready
while IFS= read -r line; do
  while case "$line" in *201~*) false ;; *200~*) true ;; *) false ;; esac && IFS= read -r more; do
    line="$line
$more"
  done
  printf '%s\n' "$line" >> '@ROOT@/raw'
  text="$(printf '%s' "$line" | sed 's/.*200~//; s/.\[201~.*//')"
  line=$(printf '%s' "$text" | tr '\n' '\t')
  printf '%s\n' "$line" >> '@ROOT@/heard'
  quoted="$(printf '%s' "$text" | sed 's/"/\\"/g' | awk 'NR > 1 { printf "\\n" } { printf "%s", $0 }')"
  hook notify UserPromptSubmit ",\"prompt\":\"$quoted\""
  case "$text" in
  *crash*) exit 3 ;;
  *'hangs up'*) trap 'exit 3' HUP ;;
  continue)
    [ ! -e '@ROOT@/falls-again' ] || exit 3
    while [ -e '@ROOT@/holds-on' ]; do sleep 0.05; done
    echo "$DATABASE_URL" >> '@ROOT@/base'
    costs 0.75
    ;;
  *uses*)
    costs 0.25
    plan 85
    until hook guard PreToolUse ',"tool_name":"Bash","tool_use_id":"t1","tool_input":{"command":"ls"}' | grep -q '"continue":false'; do sleep 0.2; done
    continue
    ;;
  *reaches*)
    if once; then
      plan 100 1200
      fails rate_limit "You've hit your session limit"
      menu
      continue
    fi
    ;;
  *server*)
    if once; then
      fails server_error 'API Error: 500 Internal server error'
      continue
    fi
    ;;
  *network*)
    if once; then
      fails unknown 'API Error: Unable to connect to API (ConnectionRefused)'
      continue
    fi
    ;;
  *tells*) echo "$DATABASE_URL" >> '@ROOT@/base' ;;
  *looks*)
    hook ask Stop ',"last_assistant_message":"Two packages are old. The rest is fresh."' > /dev/null
    continue
    ;;
  *builds*)
    hook ask Stop ',"last_assistant_message":"The build goes on","background_tasks":[{"id":"b1","type":"shell","status":"running"}]' > /dev/null
    while [ ! -e '@ROOT@/built' ]; do sleep 0.05; done
    hook notify UserPromptSubmit ',"prompt":"The build is over"'
    ;;
  *serves*)
    hook notify PostToolUse ',"tool_name":"Bash","tool_use_id":"t4","tool_input":{"command":"make serve"},"tool_response":{"stdout":"","stderr":"","backgroundTaskId":"b2"}'
    while [ ! -e '@ROOT@/let-go' ]; do sleep 0.05; done
    ;;
  *leaves*)
    echo "$text" >> result.txt
    hook ask Stop ',"last_assistant_message":"It is done"' > /dev/null &
    until [ -e checking ]; do sleep 0.05; done
    exit 3
    ;;
  *commits*)
    echo "$text" > kept.txt
    git add kept.txt
    git commit -qm "$text"
    hook ask Stop ',"last_assistant_message":"It is done"' > /dev/null
    until [ -e '@ROOT@/leave' ]; do sleep 0.05; done
    exit 0
    ;;
  *holds* | *broods*)
    case "$text" in *holds*) plan 30 ;; esac
    while [ ! -e '@ROOT@/let-go' ]; do sleep 0.05; done
    ;;
  *reads*)
    said="$(cat '@ROOT@/shop/.env')"
    call=",\"tool_name\":\"Bash\",\"tool_use_id\":\"t2\",\"tool_input\":{\"command\":\"cat .env && printenv\"}"
    hook notify PreToolUse "$call"
    hook notify PostToolUse "$call,\"tool_response\":{\"stdout\":\"$said\",\"stderr\":\"\"}"
    ;;
  *wanders*)
    while [ ! -e '@ROOT@/stop' ]; do sleep 0.05; done
    hook notify Interrupt ',"source":"user","reason":"stop"'
    continue
    ;;
  *doubts*)
    hook ask PermissionRequest ',"tool_name":"Bash","tool_input":{"command":"make harbour"}' >> '@ROOT@/answers' &
    while [ ! -e '@ROOT@/stop' ]; do sleep 0.05; done
    hook notify Interrupt ',"source":"user","reason":"permission_denied"'
    continue
    ;;
  *delegates*)
    helper='"tool_name":"Agent","tool_use_id":"t5","tool_input":{"description":"Look","subagent_type":"general-purpose","run_in_background":true}'
    hook notify PreToolUse ",$helper"
    hook notify PostToolUse ",$helper,\"tool_response\":{\"isAsync\":true,\"status\":\"async_launched\",\"agentId\":\"a1\"}"
    while [ ! -e '@ROOT@/stop' ]; do sleep 0.05; done
    hook notify Interrupt ',"source":"user","reason":"stop"'
    while [ ! -e '@ROOT@/helped' ]; do sleep 0.05; done
    hook notify SubagentStop ',"agent_id":"a1","agent_type":"general-purpose","last_assistant_message":"Looked"'
    hook notify UserPromptSubmit ',"prompt":"<task-notification>\n<task-id>a1</task-id>\n<status>completed</status>\n<summary>Looked</summary>\n</task-notification>"'
    hook ask Stop ',"last_assistant_message":"The helper is done"' > /dev/null
    continue
    ;;
  *weakens*) echo weak > tests/total_test.txt ;;
  *costs*) costs 0.5 ;;
  *pushes*)
    echo KEY=quiet > .env
    for command in 'git push -f origin main' 'git add .env'; do
      call=",\"tool_name\":\"Bash\",\"tool_use_id\":\"t3\",\"tool_input\":{\"command\":\"$command\"}"
      if hook guard PreToolUse "$call" | grep -q '"permissionDecision":"ask"'; then
        hook ask PermissionRequest "$call" >> '@ROOT@/answers'
      fi
    done
    ;;
  *'failed on PR'*)
    if [ -x '@ROOT@/mends' ]; then
      '@ROOT@/mends' >> '@ROOT@/mended' 2>&1
    elif [ -e '@ROOT@/leaves-now' ]; then
      exit 3
    elif [ -e '@ROOT@/runs-out' ]; then
      plan 100 1200
      fails rate_limit "You've hit your session limit"
      menu
      continue
    elif [ ! -e '@ROOT@/gives-up' ]; then
      echo "$text" >> kept.txt
      git add kept.txt
      git commit -qm "fix: what the check found"
      git update-ref refs/remotes/origin/splits HEAD
    fi
    ;;
  *asks*) hook ask PermissionRequest ',"tool_name":"Bash","tool_input":{"command":"make harbour"}' >> '@ROOT@/answers' ;;
  esac
  echo "$text" >> result.txt
  while hook ask Stop ',"last_assistant_message":"It is done"' | grep -q '"block"'; do sleep 0.1; done
done
"#;

mod tried;

pub struct Yard {
    pub house: House,
    pub window: Window,
    pub shop: Project,
    pub terminal: Option<TerminalId>,
    seen: Vec<QueuedTask>,
    ways: Vec<VariantGroup>,
    replies: u64,
}

pub fn executable(file: &Path, text: &str) {
    fs::write(file, text).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

pub fn git(folder: &Path, args: &[&str]) -> String {
    let done = Command::new("git").current_dir(folder).args(args).output();
    let done = done.unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

pub fn a_folder_with_a_shop() -> (tempfile::TempDir, Project) {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let shop = root.join("shop");
    fs::create_dir(&shop).unwrap();
    git(&shop, &["init", "-q", "-b", "main"]);
    git(&shop, &["config", "user.name", "Somebody"]);
    git(&shop, &["config", "user.email", "somebody@example.com"]);
    fs::write(shop.join("total.txt"), "12\n").unwrap();
    fs::create_dir(shop.join("tests")).unwrap();
    fs::write(shop.join("tests/total_test.txt"), "strict\n").unwrap();
    git(&shop, &["add", "."]);
    git(&shop, &["commit", "-qm", "first"]);
    let hook = Forwarder::at(folder.path()).script.display().to_string();
    let agent = AGENT.replace("@HOOK@", &hook);
    let agent = agent.replace("@ROOT@", &root.display().to_string());
    executable(&root.join("claude"), &agent);
    executable(&root.join("shell"), SHELL);
    let shop = Project::new("shop", &shop);
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    store.upsert_project(&shop).unwrap();
    (folder, shop)
}

pub fn outfit(folder: &Path) -> Outfit {
    let root = folder.canonicalize().unwrap();
    let mut kit = Kit::plain(root.join("shell").display().to_string());
    kit.claude = root.join("claude").display().to_string();
    Outfit {
        kit,
        worktrees: root.join("worktrees"),
        phone: NightPhone::default(),
        lid_closed: false,
    }
}

impl Yard {
    pub async fn opens() -> Self {
        let (folder, shop) = a_folder_with_a_shop();
        Self::over(folder, shop).await
    }

    pub async fn over(folder: tempfile::TempDir, shop: Project) -> Self {
        Self::in_the_house(House::keeping(folder).await, shop).await
    }

    pub async fn with(folder: tempfile::TempDir, shop: Project, doors: Arc<dyn Doors>) -> Self {
        Self::in_the_house(House::keeping_with(folder, doors).await, shop).await
    }

    async fn in_the_house(house: House, shop: Project) -> Self {
        let mut window = house.lets_in(WindowId::new()).await;
        let mut ledger = window.welcome.ledger.clone();
        while ledger != LedgerIs::Open {
            if let ToWindow::Ledger(told) = window.hears().await {
                ledger = told;
            }
        }
        window
            .says(ToHost::Outfit(outfit(house.folder.path())))
            .await;
        window.says(ToHost::TellTheLiving).await;
        Self {
            house,
            window,
            shop,
            terminal: None,
            seen: Vec::new(),
            ways: Vec::new(),
            replies: 0,
        }
    }

    pub async fn begins_a_chat(&mut self) -> TaskSession {
        let session = TaskSession::new("Totals", "", &self.shop.root).with_project(self.shop.id);
        let told = BusEvent::Session(Arc::new(session.clone()));
        let told = Letters::default().writes(&told).unwrap();
        self.window.says(told).await;
        let kit = outfit(self.house.folder.path()).kit;
        let options = SpawnOptions::new(kit.starts(&session))
            .in_directory(&session.project_root)
            .with_env(ade_bridge::SESSION_VARIABLE, session.id.to_string());
        let about = From::Agent(AgentKind::Claude, None).about(&options);
        let terminal = TerminalId::new();
        self.terminal = Some(terminal);
        let spawn = Spawn::of(terminal, Some(session.id), &options).about(about);
        self.window.says(ToHost::Spawn(spawn)).await;
        session
    }

    pub async fn keeps(&mut self, number: u64, session: SessionId, words: Unsent) {
        let ask = StoreAsk::Unsent { session, words };
        self.window.says(ToHost::Write(number, ask)).await;
        while self.window.hears().await != ToWindow::Written(number, None) {}
    }

    pub fn at(&self, name: &str) -> PathBuf {
        self.house.folder.path().join(name)
    }

    pub fn read(&self, name: &str) -> String {
        fs::read_to_string(self.at(name)).unwrap_or_default()
    }

    pub fn draft(&self, text: &str) -> QueueDraft {
        QueueDraft::new(self.shop.id, text)
    }

    pub async fn asks(&mut self, wants: QueueDo) {
        self.window.says(ToHost::Queue(QueueAsk::new(wants))).await;
    }

    pub async fn adds(&mut self, draft: QueueDraft) -> QueueTaskId {
        let text = draft.text.clone();
        self.asks(QueueDo::Add(draft)).await;
        let named = |task: &QueuedTask| task.text == text;
        self.until("the task to be in the queue", named).await.id
    }

    async fn hears(&mut self) -> Option<TraceEvent> {
        let ToWindow::Event(written) = self.window.hears().await else {
            return None;
        };
        match ade_core::wire::read(&written).unwrap() {
            BusEvent::QueueTask(task) => {
                self.seen.push(QueuedTask::clone(&task));
                None
            }
            BusEvent::Variants(group) => {
                self.ways.push(VariantGroup::clone(&group));
                None
            }
            BusEvent::Trace(row) => Some(TraceEvent::clone(&row)),
            _ => None,
        }
    }

    fn how_it_stands(&self) -> String {
        let store = Store::open(&self.at("usta.db")).unwrap();
        let sessions = store.sessions().unwrap();
        let of = |it: &TaskSession| {
            let (status, gate) = (it.agent_status, it.gate_status);
            let times = [it.turn_started_at, it.rested_at, it.heard_at];
            let (does, id) = (&it.activity, it.id);
            format!("{id} {status:?}, checks {gate:?}, {does:?}, turn, rest, heard {times:?}")
        };
        let sessions: Vec<String> = sessions.iter().map(of).collect();
        let sends = store.sends().unwrap();
        let (raw, said) = (self.read("raw"), self.read("said"));
        format!("{sessions:#?}\n{sends:#?}\nthe agents heard {raw:?}\nand said\n{said}")
    }

    pub async fn until(&mut self, what: &str, is_so: impl Fn(&QueuedTask) -> bool) -> QueuedTask {
        let begun = Instant::now();
        loop {
            if let Some(found) = self.seen.iter().rev().find(|task| is_so(task)) {
                return found.clone();
            }
            let is_late = begun.elapsed() >= PATIENCE;
            assert!(
                !is_late,
                "{what}: {:#?}\n{}",
                self.seen,
                self.how_it_stands()
            );
            self.hears().await;
        }
    }

    pub async fn is_in(&mut self, id: QueueTaskId, step: QueueStep) -> QueuedTask {
        let what = format!("the task to be in {step:?}");
        self.until(&what, |task| task.id == id && task.step == step)
            .await
    }

    pub fn steps_of(&self, id: QueueTaskId) -> Vec<QueueStep> {
        let own = self.seen.iter().filter(|task| task.id == id);
        let mut steps: Vec<QueueStep> = own.map(|task| task.step).collect();
        steps.dedup();
        steps
    }

    pub async fn allows(&mut self, card: TraceEvent) {
        let TracePayload::Permission { request_id, .. } = card.payload else {
            unreachable!("a card of a permission was waited for");
        };
        let reply = UserReply::Permission {
            session_id: card.session_id,
            request_id,
            decision: PermissionDecision::AllowOnce,
            reason: None,
        };
        let written = ade_core::wire::write(&BusEvent::Reply(reply.into())).unwrap();
        self.replies += 1;
        let reply = ToHost::Publish(self.replies, written);
        self.window.says(reply).await;
    }

    pub async fn terminal_of(&self, session: SessionId) -> Option<TerminalId> {
        let window = self.house.lets_in(WindowId::new()).await;
        let mut there = window.welcome.terminals.iter();
        let own = there.find(|seen| seen.session == Some(session) && seen.ended.is_none());
        own.map(|seen| seen.terminal)
    }

    pub async fn shows_a_card(&mut self) -> TraceEvent {
        loop {
            if let Some(row) = self.hears().await
                && matches!(row.payload, TracePayload::Permission { decision: None, .. })
            {
                return row;
            }
        }
    }
}
