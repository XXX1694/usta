use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use ade_bridge::Forwarder;
use ade_core::{
    BusEvent, Cause, PermissionDecision, Project, QueueAsk, QueueDo, QueueDraft, QueueReason,
    QueueStep, QueueTaskId, QueuedTask, Store, TaskCheck, TaskPlace, TraceEvent, TracePayload,
    UserReply, WindowId,
};
use ade_host::launch::Kit;
use ade_host::wire::{LedgerIs, Outfit, ToHost, ToWindow};
use ade_project::{Approvals, Run};

use crate::house::House;
use crate::window::{PATIENCE, Window};

const SHELL: &str = "#!/bin/sh\nexec /bin/sh -c \"$4\"\n";
const AGENT: &str = r#"#!/bin/sh
hook() {
  printf '{"hook_event_name":"%s","session_id":"talk-%s","cwd":"%s","permission_mode":"default"%s}' "$2" "$USTA_SESSION" "$PWD" "$3" |
    '@HOOK@' "$1" "$2"
}
stty -echo
printf '\033[?2004h'
echo "$PWD $*" >> '@ROOT@/started'
hook notify SessionStart ',"source":"startup"'
echo ready
while IFS= read -r line; do
  text="$(printf '%s' "$line" | sed 's/.*200~//; s/.\[201~.*//')"
  echo "$text" >> '@ROOT@/heard'
  hook notify UserPromptSubmit ",\"prompt\":\"$text\""
  case "$text" in
  *crash*) exit 3 ;;
  continue) [ ! -e '@ROOT@/falls-again' ] || exit 3 ;;
  *holds*) while [ ! -e '@ROOT@/let-go' ]; do sleep 0.05; done ;;
  *asks*) hook ask PermissionRequest ',"tool_name":"Bash","tool_input":{"command":"make harbour"}' >> '@ROOT@/answers' ;;
  esac
  echo "$text" >> result.txt
  while hook ask Stop ',"last_assistant_message":"It is done"' | grep -q '"block"'; do sleep 0.1; done
done
"#;

struct Yard {
    house: House,
    window: Window,
    shop: Project,
    seen: Vec<QueuedTask>,
}

fn executable(file: &Path, text: &str) {
    fs::write(file, text).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

fn git(folder: &Path, args: &[&str]) {
    let done = Command::new("git").current_dir(folder).args(args).output();
    let done = done.unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
}

fn a_folder_with_a_shop() -> (tempfile::TempDir, Project) {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let shop = root.join("shop");
    fs::create_dir(&shop).unwrap();
    git(&shop, &["init", "-q", "-b", "main"]);
    git(&shop, &["config", "user.name", "Somebody"]);
    git(&shop, &["config", "user.email", "somebody@example.com"]);
    fs::write(shop.join("total.txt"), "12\n").unwrap();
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

fn outfit(folder: &Path) -> Outfit {
    let root = folder.canonicalize().unwrap();
    let mut kit = Kit::plain(root.join("shell").display().to_string());
    kit.claude = root.join("claude").display().to_string();
    Outfit {
        kit,
        worktrees: root.join("worktrees"),
        with_their_own_line: BTreeSet::new(),
    }
}

impl Yard {
    async fn opens() -> Self {
        let (folder, shop) = a_folder_with_a_shop();
        Self::over(folder, shop).await
    }

    async fn over(folder: tempfile::TempDir, shop: Project) -> Self {
        let house = House::keeping(folder).await;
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
            seen: Vec::new(),
        }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.house.folder.path().join(name)
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.at(name)).unwrap_or_default()
    }

    fn draft(&self, text: &str) -> QueueDraft {
        QueueDraft::new(self.shop.id, text)
    }

    async fn asks(&mut self, wants: QueueDo) {
        self.window.says(ToHost::Queue(QueueAsk::new(wants))).await;
    }

    async fn adds(&mut self, draft: QueueDraft) -> QueueTaskId {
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
            BusEvent::Trace(row) => Some(TraceEvent::clone(&row)),
            _ => None,
        }
    }

    async fn until(&mut self, what: &str, is_so: impl Fn(&QueuedTask) -> bool) -> QueuedTask {
        let begun = Instant::now();
        loop {
            if let Some(found) = self.seen.iter().rev().find(|task| is_so(task)) {
                return found.clone();
            }
            assert!(begun.elapsed() < PATIENCE, "{what}: {:#?}", self.seen);
            self.hears().await;
        }
    }

    async fn is_in(&mut self, id: QueueTaskId, step: QueueStep) -> QueuedTask {
        let what = format!("the task to be in {step:?}");
        self.until(&what, |task| task.id == id && task.step == step)
            .await
    }

    fn steps_of(&self, id: QueueTaskId) -> Vec<QueueStep> {
        let own = self.seen.iter().filter(|task| task.id == id);
        let mut steps: Vec<QueueStep> = own.map(|task| task.step).collect();
        steps.dedup();
        steps
    }

    async fn shows_a_card(&mut self) -> TraceEvent {
        loop {
            if let Some(row) = self.hears().await
                && matches!(row.payload, TracePayload::Permission { decision: None, .. })
            {
                return row;
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_goes_to_its_own_copy_and_is_done_without_a_hand() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("Fix the rounding")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("heard"), "Fix the rounding\n", "once");
    assert_eq!(
        yard.steps_of(id),
        [
            QueueStep::Waiting,
            QueueStep::Preparing,
            QueueStep::Starting,
            QueueStep::Working,
            QueueStep::Done,
        ]
    );
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = done.session_id.unwrap();
    let known = loop {
        if let Some(known) = store.session(session).unwrap() {
            break known;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(known.title, "Fix the rounding");
    assert!(known.slot.is_some());
    let result = fs::read_to_string(known.project_root.join("result.txt")).unwrap();
    assert_eq!(result, "Fix the rounding\n");
    assert!(!yard.shop.root.join("result.txt").exists());
    let runs = store.runs_of(id).unwrap();
    assert_eq!((runs.len(), runs[0].session_id), (1, session));
}

#[tokio::test(flavor = "multi_thread")]
async fn two_work_at_once_and_the_third_comes_when_one_is_done() {
    let mut yard = Yard::opens().await;
    let mut all = Vec::new();
    for text in ["one holds", "two holds", "three"] {
        all.push(yard.adds(yard.draft(text)).await);
    }
    yard.is_in(all[0], QueueStep::Working).await;
    yard.is_in(all[1], QueueStep::Working).await;
    let third = all[2];
    let waits = |task: &QueuedTask| task.id == third && task.reason == Some(QueueReason::Places);
    yard.until("the third to wait for a place", waits).await;
    fs::write(yard.at("let-go"), "").unwrap();
    for id in all {
        yard.is_in(id, QueueStep::Done).await;
    }
    let started = yard.read("started");
    assert_eq!(started.lines().count(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn who_asks_gives_its_place_away_and_goes_on_after_the_answer() {
    let mut yard = Yard::opens().await;
    yard.asks(QueueDo::Set {
        at_once: Some(1),
        reserve: None,
    })
    .await;
    let asking = yard.adds(yard.draft("one asks")).await;
    let card = yard.shows_a_card().await;
    let asked = yard.is_in(asking, QueueStep::Asked).await;
    assert_eq!(asked.reason, Some(QueueReason::Permission));
    let other = yard.adds(yard.draft("another")).await;
    yard.is_in(other, QueueStep::Done).await;
    let TracePayload::Permission { request_id, .. } = card.payload else {
        unreachable!("a card of a permission was waited for");
    };
    let reply = UserReply::Permission {
        session_id: card.session_id,
        request_id,
        decision: PermissionDecision::Allow,
    };
    let written = ade_core::wire::write(&BusEvent::Reply(reply.into())).unwrap();
    yard.window.says(ToHost::Publish(1, written)).await;
    yard.is_in(asking, QueueStep::Done).await;
    assert!(yard.read("answers").contains("\"allow\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_falls_goes_on_with_its_conversation() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("this will crash")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    assert!(done.mended);
    assert_eq!(yard.read("heard"), "this will crash\ncontinue\n");
    let started = yard.read("started");
    let started: Vec<&str> = started.lines().collect();
    let conversation = format!("--resume talk-{}", done.session_id.unwrap());
    assert_eq!(started.len(), 2, "{started:?}");
    assert!(!started[0].contains("--resume"), "{started:?}");
    assert!(started[1].contains(&conversation), "{started:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_falls_twice_is_left_and_its_session_says_why() {
    let mut yard = Yard::opens().await;
    fs::write(yard.at("falls-again"), "").unwrap();
    let id = yard.adds(yard.draft("this will crash")).await;
    let ended = yard.is_in(id, QueueStep::Stopped).await;
    let crashed = Cause::Crashed { code: 3 };
    assert_eq!(ended.reason, Some(QueueReason::CrashAgain(crashed.clone())));
    assert_eq!(yard.read("started").lines().count(), 2, "once more, not on");
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = ended.session_id.unwrap();
    let begun = Instant::now();
    loop {
        let known = store.session(session).unwrap();
        let trouble = known.and_then(|known| known.trouble);
        if trouble.is_some_and(|trouble| trouble.cause == crashed) {
            break;
        }
        assert!(begun.elapsed() < PATIENCE, "the session says nothing");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_setup_that_fails_ends_the_task_before_an_agent_starts() {
    let (folder, shop) = a_folder_with_a_shop();
    let run = Run {
        setup: Some("echo no such tool; exit 7".to_owned()),
        ..Run::default()
    };
    Approvals::at(folder.path())
        .approve_run(shop.id, &run)
        .unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("Fix the rounding")).await;
    let failed = yard.is_in(id, QueueStep::Failed).await;
    let Some(QueueReason::Setup(last)) = failed.reason else {
        panic!("{failed:?}");
    };
    assert!(last.contains("no such tool"), "{last}");
    assert_eq!(yard.read("started"), "");
    let main = QueueDraft {
        place: TaskPlace::Main,
        ..yard.draft("in the folder itself")
    };
    let id = yard.adds(main).await;
    yard.is_in(id, QueueStep::Done).await;
    assert!(yard.shop.root.join("result.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_check_a_person_typed_decides_and_not_the_agent() {
    let mut yard = Yard::opens().await;
    let checked = |line: &str, text: &str, yard: &Yard| QueueDraft {
        check: TaskCheck::Own(line.to_owned()),
        ..yard.draft(text)
    };
    let good = checked("grep -q total result.txt", "write the total", &yard);
    let good = yard.adds(good).await;
    yard.is_in(good, QueueStep::Done).await;
    assert!(yard.steps_of(good).contains(&QueueStep::Checking));
    let bad = checked("grep -q sum result.txt", "write no such thing", &yard);
    let bad = yard.adds(bad).await;
    let failed = yard.is_in(bad, QueueStep::Failed).await;
    assert!(matches!(failed.reason, Some(QueueReason::Checks(_))));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_that_was_stopped_takes_its_agent_along() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one holds")).await;
    yard.is_in(id, QueueStep::Working).await;
    yard.asks(QueueDo::Stop(id)).await;
    let stopped = yard.is_in(id, QueueStep::Stopped).await;
    assert_eq!(stopped.reason, Some(QueueReason::Person));
    let begun = Instant::now();
    loop {
        let window = yard.house.lets_in(WindowId::new()).await;
        if window.welcome.terminals.iter().all(|it| it.ended.is_some()) {
            break;
        }
        assert!(begun.elapsed() < PATIENCE, "its agent is still there");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_left_goes_on_with_what_waited() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one holds")).await;
    yard.is_in(first, QueueStep::Working).await;
    yard.asks(QueueDo::Set {
        at_once: Some(1),
        reserve: None,
    })
    .await;
    let second = yard.adds(yard.draft("two")).await;
    let shop = yard.shop.clone();
    drop(yard.window);
    let folder = yard.house.stops().await;
    fs::write(folder.path().join("let-go"), "").unwrap();
    let mut yard = Yard::over(folder, shop).await;
    yard.is_in(first, QueueStep::Done).await;
    yard.is_in(second, QueueStep::Done).await;
    let heard = yard.read("heard");
    let heard: Vec<&str> = heard.lines().collect();
    assert_eq!(heard, ["one holds", "continue", "two"]);
}
