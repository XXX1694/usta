use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{env, fs};

use ade_bridge::{Forwarder, Installer};
use ade_core::{
    BusEvent, ModelChoice, PermissionMode, Project, QuestionAnswer, QueueAsk, QueueDo, QueueDraft,
    QueueReason, QueueStep, QueuedTask, Store, TaskCheck, TraceEvent, TracePayload, UserReply,
};
use ade_host::launch::{Kit, NightPhone};
use ade_host::wire::{LedgerIs, Outfit, ToHost, ToWindow};
use ade_host::{Place, reach, stop_for_the_person};

use crate::window::Window;

const LONGEST: Duration = Duration::from_secs(8 * 60);
const TASKS: [(&str, &str); 3] = [
    (
        "Read total.txt, then write a file double.txt with that number doubled. Use the Read and Write tools, run no command.",
        "test \"$(tr -d '[:space:]' < double.txt)\" = 24",
    ),
    (
        "Ask me with the AskUserQuestion tool which colour I want, red or blue. Then write my answer, one word, into colour.txt with the Write tool. Run no command.",
        "test -s colour.txt",
    ),
    (
        "Write a file hello.txt with the one word hello. Use the Write tool, run no command.",
        "grep -qi hello hello.txt",
    ),
];

struct Ground {
    root: PathBuf,
    host: PathBuf,
    data: tempfile::TempDir,
    place: Place,
}

fn asked_for(name: &str) -> PathBuf {
    let told = env::var_os(name).unwrap_or_else(|| panic!("{name} says where"));
    PathBuf::from(told)
}

fn tells(what: &str) {
    println!("{} {what}", ade_core::time::now().format("%H:%M:%S"));
}

fn runs(program: &str, args: &[&str], at: &Path) -> String {
    let done = Command::new(program).args(args).current_dir(at).output();
    String::from_utf8_lossy(&done.unwrap().stdout).into_owned()
}

fn who_keeps_the_mac_awake() -> String {
    let told = runs("/usr/bin/pmset", &["-g", "assertions"], Path::new("/"));
    let own = told.lines().filter(|line| line.contains("usta-host"));
    own.map(str::trim).collect::<Vec<_>>().join("; ")
}

fn lays_a_shop(shop: &Path) {
    fs::create_dir(shop).unwrap();
    fs::write(shop.join("total.txt"), "12\n").unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "Somebody"],
        &["config", "user.email", "somebody@example.com"],
        &["add", "."],
        &["commit", "-qm", "first"],
    ] {
        runs("git", args, shop);
    }
}

impl Ground {
    fn is_laid() -> Self {
        let root = asked_for("USTA_LIVE_GROUND").canonicalize().unwrap();
        let data = tempfile::tempdir().unwrap();
        let place = Place::of(data.path()).keeping(&data.path().join("usta.db"));
        Self {
            host: asked_for("USTA_LIVE_HOST"),
            root,
            data,
            place,
        }
    }

    fn shop(&self) -> Project {
        let shop = self.root.join("shop");
        if !shop.join(".git").exists() {
            lays_a_shop(&shop);
        }
        let shop = Project::new("shop", shop);
        self.store().upsert_project(&shop).unwrap();
        shop
    }

    fn store(&self) -> Store {
        Store::open(&self.data.path().join("usta.db")).unwrap()
    }

    fn outfit(&self) -> Outfit {
        let installer = Installer::new(Forwarder::at(self.data.path()));
        let mut kit = Kit::plain(env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_owned()));
        kit.status_line = Some(installer.for_one_session());
        Outfit {
            kit,
            worktrees: self.root.join("worktrees"),
            phone: NightPhone::default(),
            lid_closed: false,
            menu_bar: false,
        }
    }

    async fn window(&self) -> Window {
        let mut window = Window::greets(reach(&self.place, &self.host).await.unwrap()).await;
        let mut ledger = window.welcome.ledger.clone();
        while ledger != LedgerIs::Open {
            if let ToWindow::Ledger(told) = window.hears().await {
                ledger = told;
            }
        }
        window.says(ToHost::Outfit(self.outfit())).await;
        window.says(ToHost::TellTheLiving).await;
        window
    }

    async fn stands(&self, what: &str, is_so: impl Fn(&[QueuedTask]) -> bool) -> Vec<QueuedTask> {
        let (begun, store) = (Instant::now(), self.store());
        let mut before = Vec::new();
        loop {
            let tasks = store.queue().unwrap();
            let steps: Vec<_> = tasks
                .iter()
                .map(|it| (it.step, it.reason.clone()))
                .collect();
            if steps != before {
                tells(&format!("{steps:?}, awake: {}", who_keeps_the_mac_awake()));
                before = steps;
            }
            if is_so(&tasks) {
                return tasks;
            }
            let wants_trust = |task: &QueuedTask| task.reason == Some(QueueReason::Trust);
            if tasks.iter().any(wants_trust) {
                tells(&format!("{:?}", stop_for_the_person(&self.place).await));
                panic!(
                    "a person has to trust {} first",
                    self.root.join("shop").display()
                );
            }
            assert!(begun.elapsed() < LONGEST, "{what}: {tasks:#?}");
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
}

async fn question_in(window: &mut Window) -> TraceEvent {
    loop {
        let ToWindow::Event(written) = window.hears().await else {
            continue;
        };
        if let BusEvent::Trace(row) = ade_core::wire::read(&written).unwrap()
            && matches!(row.payload, TracePayload::Question { answer: None, .. })
        {
            return TraceEvent::clone(&row);
        }
    }
}

fn is_told(tasks: &[QueuedTask], step: QueueStep) -> usize {
    tasks.iter().filter(|task| task.step == step).count()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "runs the real Claude Code three times and spends the plan of a person"]
async fn a_short_night_with_the_real_claude() {
    let ground = Ground::is_laid();
    let shop = ground.shop();
    let mut window = ground.window().await;
    for (text, check) in TASKS {
        let draft = QueueDraft {
            model: ModelChoice::Haiku,
            mode: PermissionMode::AcceptEdits,
            check: TaskCheck::Own(check.to_owned()),
            ..QueueDraft::new(shop.id, text)
        };
        window
            .says(ToHost::Queue(QueueAsk::new(QueueDo::Add(draft))))
            .await;
    }
    while ground.store().queue().unwrap().len() < TASKS.len() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(window);
    tells("the window is closed");

    let is_night = |tasks: &[QueuedTask]| {
        let ended = tasks.iter().filter(|task| task.step.is_over()).count();
        ended == 2 && is_told(tasks, QueueStep::Asked) == 1 || ended == TASKS.len()
    };
    let tasks = ground.stands("two are over and one asks", is_night).await;
    assert_eq!(is_told(&tasks, QueueStep::Asked), 1, "{tasks:#?}");
    tells("the window is open again");

    let mut window = ground.window().await;
    let card = question_in(&mut window).await;
    let TracePayload::Question {
        request_id,
        question,
        options,
        ..
    } = card.payload
    else {
        unreachable!("a question was waited for");
    };
    tells(&format!("{question} {options:?}"));
    let index = options
        .iter()
        .position(|it| it.to_lowercase().contains("blue"));
    let reply = UserReply::Question {
        session_id: card.session_id,
        request_id,
        answer: QuestionAnswer::Chosen {
            index: index.unwrap(),
        },
    };
    let written = ade_core::wire::write(&BusEvent::Reply(reply.into())).unwrap();
    window.says(ToHost::Publish(1, written)).await;
    let all = |tasks: &[QueuedTask]| tasks.iter().all(|task| task.step.is_over());
    let tasks = ground.stands("the answered one is over", all).await;

    while ground.store().mornings().unwrap().len() < TASKS.len() {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let store = ground.store();
    for morning in store.mornings().unwrap() {
        let task = tasks.iter().find(|task| task.id == morning.task).unwrap();
        let proof = morning.proof.as_ref().and_then(ade_core::Proof::evidence);
        tells(&format!(
            "{:?}: {:?}, {:?}, {:?}, {} s, {:?} dollars",
            task.text.chars().take(24).collect::<String>(),
            morning.outcome,
            proof.map(|it| it.line),
            morning.notices,
            morning.cost.seconds,
            morning.cost.dollars,
        ));
    }
    for send in store.sends().unwrap() {
        tells(&format!("typed once: {} {:?}", send.key, send.state));
    }
    tokio::time::sleep(Duration::from_secs(70)).await;
    tells(&format!(
        "a minute later, awake: [{}]",
        who_keeps_the_mac_awake()
    ));
    drop(window);
    tells(&format!("{:?}", stop_for_the_person(&ground.place).await));
    assert_eq!(is_told(&tasks, QueueStep::Done), TASKS.len(), "{tasks:#?}");
    assert_eq!(store.sends().unwrap().len(), TASKS.len(), "nothing else");
}
