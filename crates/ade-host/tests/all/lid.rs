use std::cell::Cell;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use ade_core::{
    AgentStatus, BusEvent, LidHold, QueueAsk, QueueDo, QueueRules, TaskSession, WindowId, wire,
};
use ade_host::parent::{Watched, Worker, watches_beside};
use ade_host::wire::{LedgerIs, Outfit, ToHost, ToWindow};
use ade_host::{Given, Lid, READY, watches_the_lid, watches_with_the_lid};

use crate::house::{House, PretendedLid};
use crate::own_process::ran_in_its_own_process;
use crate::window::{PATIENCE, Window};
use crate::yard::{Yard, outfit};

async fn the_queue_says(window: &mut Window, what: &str, is_so: impl Fn(&QueueRules) -> bool) {
    let hears = async {
        loop {
            let ToWindow::Event(written) = window.hears().await else {
                continue;
            };
            match wire::read(&written).unwrap() {
                BusEvent::QueueState(rules) if is_so(&rules) => break,
                _ => {}
            }
        }
    };
    let heard = tokio::time::timeout(PATIENCE, hears).await;
    assert!(heard.is_ok(), "{what}");
}

async fn somebody_works(window: &mut Window, number: u64) {
    let mut session = TaskSession::new("shop", "", "/work/shop");
    session.agent_status = AgentStatus::Working;
    let written = wire::write(&BusEvent::Session(Arc::new(session))).unwrap();
    window.says(ToHost::Publish(number, written)).await;
}

async fn the_switch_is(yard: &mut Yard, lid_closed: bool) {
    let outfit = Outfit {
        lid_closed,
        ..outfit(yard.house.folder.path())
    };
    yard.window.says(ToHost::Outfit(outfit)).await;
}

fn heard(lid: &PretendedLid) -> Vec<bool> {
    let mut heard = lid.heard.lock().unwrap().clone();
    heard.dedup();
    heard
}

#[tokio::test(flavor = "multi_thread")]
async fn the_switch_of_a_window_holds_the_lid_while_an_agent_works_and_off_gives_it_back() {
    let mut yard = Yard::opens().await;
    let lid = yard.house.lid.clone();
    somebody_works(&mut yard.window, 1).await;
    yard.asks(QueueDo::Pause).await;
    the_queue_says(&mut yard.window, "the pause", |rules| rules.paused).await;
    assert_eq!(
        heard(&lid),
        Vec::<bool>::new(),
        "an agent works, nobody switched it on"
    );

    the_switch_is(&mut yard, true).await;
    let holds = |rules: &QueueRules| rules.lid == LidHold::Holds;
    the_queue_says(&mut yard.window, "the lid to be held", holds).await;
    assert_eq!(heard(&lid), [false]);

    the_switch_is(&mut yard, false).await;
    let rests = |rules: &QueueRules| rules.lid == LidHold::Rests;
    the_queue_says(&mut yard.window, "the lid to be given back", rests).await;
    assert_eq!(heard(&lid), [false, true]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_leaves_gives_the_lid_back_and_a_new_one_obeys_a_window_not_its_file() {
    let mut yard = Yard::opens().await;
    let (lid, shop) = (yard.house.lid.clone(), yard.shop.clone());
    the_switch_is(&mut yard, true).await;
    yard.asks(QueueDo::Pause).await;
    the_queue_says(&mut yard.window, "the pause", |rules| rules.paused).await;
    assert_eq!(heard(&lid), Vec::<bool>::new(), "nobody works yet");
    somebody_works(&mut yard.window, 1).await;
    the_queue_says(&mut yard.window, "the lid", |rules| {
        rules.lid == LidHold::Holds
    })
    .await;

    let Yard { house, window, .. } = yard;
    drop(window);
    let folder = house.stops().await;
    let begun = std::time::Instant::now();
    while heard(&lid) != [false, true] {
        assert!(begun.elapsed() < PATIENCE, "given back: {:?}", heard(&lid));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let house = House::keeping(folder).await;
    let kept = fs::read_to_string(house.place.folder.join("queue.json")).unwrap();
    assert!(
        kept.contains("\"lid_closed\":true"),
        "the file says on: {kept}"
    );
    let mut window = house.lets_in(WindowId::new()).await;
    let mut ledger = window.welcome.ledger.clone();
    while ledger != LedgerIs::Open {
        if let ToWindow::Ledger(told) = window.hears().await {
            ledger = told;
        }
    }
    window.says(ToHost::TellTheLiving).await;
    somebody_works(&mut window, 1).await;
    let pause = ToHost::Queue(QueueAsk::new(QueueDo::Pause));
    window.says(pause).await;
    the_queue_says(&mut window, "the pause", |rules| rules.paused).await;
    let resume = ToHost::Queue(QueueAsk::new(QueueDo::Resume));
    window.says(resume).await;
    let rests = |rules: &QueueRules| !rules.paused && rules.lid == LidHold::Rests;
    the_queue_says(&mut window, "two rounds of the queue", rests).await;
    assert_eq!(heard(&house.lid), Vec::<bool>::new(), "no window said so");

    let on = Outfit {
        lid_closed: true,
        ..outfit(house.folder.path())
    };
    window.says(ToHost::Outfit(on)).await;
    let holds = |rules: &QueueRules| rules.lid == LidHold::Holds;
    the_queue_says(&mut window, "the lid to be held again", holds).await;
    assert_eq!(heard(&house.lid), [false]);
    drop(shop);
}

const MARK: &str = "lid-held";

struct Beside {
    folder: tempfile::TempDir,
    lid: PretendedLid,
    seen: Mutex<Vec<(Worker, Given)>>,
}

impl Beside {
    fn a_held_lid() -> Arc<Self> {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(MARK), "1").unwrap();
        Arc::new(Self {
            folder,
            lid: PretendedLid::default(),
            seen: Mutex::default(),
        })
    }

    fn sees_at(&self, worker: Worker, now: SystemTime) {
        let mut lid = self.lid.clone();
        let given = watches_the_lid(self.folder.path(), &mut lid, worker, now);
        self.seen.lock().unwrap().push((worker, given));
    }

    fn sees(&self, worker: Worker) {
        self.sees_at(worker, SystemTime::now());
    }

    fn was_given(&self, at: Worker) -> Vec<Given> {
        let seen = self.seen.lock().unwrap();
        let of_it = seen.iter().filter(|(worker, _)| *worker == at);
        of_it.map(|(_, given)| *given).collect()
    }

    fn is_marked(&self) -> bool {
        self.folder.path().join(MARK).exists()
    }
}

fn a_worker_that(does: &str) -> [OsString; 2] {
    [OsString::from("-c"), OsString::from(does)]
}

fn stands_and(then: &str) -> String {
    format!("printf '{}'; {then}", char::from(READY))
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_watches_a_worker_gives_the_lid_back_when_it_was_killed() {
    let beside = Beside::a_held_lid();
    let was = beside.folder.path().join("was").display().to_string();
    let dies_once = format!("[ -e '{was}' ] && exit 0; : > '{was}'; ");
    let words = a_worker_that(&(dies_once + &stands_and("kill -9 $$")));
    let sees = |worker| beside.sees(worker);
    let watched = watches_beside(Path::new("/bin/sh"), &words, || {}, sees).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    let ended = beside.was_given(Worker::Ended);
    assert_eq!(
        ended,
        [Given::Back, Given::NothingWasHeld],
        "the kill, the end"
    );
    assert_eq!(heard(&beside.lid), [true]);
    assert!(!beside.is_marked());
}

#[tokio::test]
async fn a_worker_that_never_stood_leaves_no_lid_behind() {
    let beside = Beside::a_held_lid();
    let words = a_worker_that("exit 3");
    let sees = |worker| beside.sees(worker);
    let watched = watches_beside(Path::new("/bin/sh"), &words, || {}, sees).await;
    assert_eq!(watched.unwrap(), Watched::NeverStood);
    assert_eq!(beside.was_given(Worker::Ended), [Given::Back]);
    assert_eq!(heard(&beside.lid), [true]);
    assert!(!beside.is_marked());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_watcher_that_is_told_to_stop_gives_the_lid_back_after_its_worker() {
    if ran_in_its_own_process() {
        return;
    }
    let beside = Beside::a_held_lid();
    let words = a_worker_that(&stands_and("exec sleep 30"));
    let (stands, stood) = tokio::sync::oneshot::channel();
    let own = Arc::clone(&beside);
    let watches = tokio::spawn(async move {
        let is_ready = || {
            let _ = stands.send(());
        };
        let sees = |worker| own.sees(worker);
        watches_beside(Path::new("/bin/sh"), &words, is_ready, sees).await
    });
    stood.await.unwrap();
    assert!(
        beside.was_given(Worker::Ended).is_empty(),
        "the worker lives"
    );
    assert_eq!(unsafe { libc::kill(libc::getpid(), libc::SIGHUP) }, 0);
    let watched = tokio::time::timeout(PATIENCE, watches).await;
    assert_eq!(watched.unwrap().unwrap().unwrap(), Watched::LeftInOrder);
    assert_eq!(beside.was_given(Worker::Ended), [Given::Back]);
    assert_eq!(heard(&beside.lid), [true]);
    assert!(!beside.is_marked());
}

#[tokio::test(start_paused = true)]
async fn the_watcher_looks_every_minute_and_gives_back_a_lid_that_gave_no_sign_for_five() {
    let beside = Beside::a_held_lid();
    let words = a_worker_that(&stands_and("sleep 0.5"));
    let (began, wall) = (tokio::time::Instant::now(), SystemTime::now());
    let sees = |worker| beside.sees_at(worker, wall + began.elapsed());
    let watched = watches_beside(Path::new("/bin/sh"), &words, || {}, sees).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    let lives = beside.was_given(Worker::Lives);
    assert!(lives.len() > 6, "it looked {} times", lives.len());
    assert_eq!(lives[..5], [Given::StillKept; 5], "minutes 0 to 4");
    assert_eq!(lives[5], Given::Back, "after five minutes without a sign");
    assert_eq!(heard(&beside.lid), [true]);
    assert_eq!(beside.was_given(Worker::Ended), [Given::NothingWasHeld]);
}

#[tokio::test(start_paused = true)]
async fn a_watcher_whose_host_left_beside_a_display_stays_and_gives_the_lid_back_when_it_may() {
    let beside = Beside::a_held_lid();
    let display = Arc::clone(&beside.lid.has_another_display);
    *display.lock().unwrap() = Some(true);
    let words = a_worker_that(&stands_and("true"));
    let (began, wall) = (tokio::time::Instant::now(), SystemTime::now());
    let (looked, let_in_at) = (Cell::new(0_usize), Cell::new(None));
    let now = || {
        looked.set(looked.get() + 1);
        let waited: Option<usize> = let_in_at.get().map(|at| looked.get() - at);
        if waited.is_some_and(|looks| looks > 3) || looked.get() > 5_000 {
            *display.lock().unwrap() = Some(false);
        }
        wall + began.elapsed()
    };
    let lets_others_in = || let_in_at.set(Some(looked.get()));
    let mut lid = beside.lid.clone();
    let held = (beside.folder.path(), &mut lid as &mut dyn Lid);
    let program = Path::new("/bin/sh");
    let watched = watches_with_the_lid(program, &words, || {}, held, now, lets_others_in).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    let stayed = looked.get() - let_in_at.get().expect("others were let in");
    assert!(
        stayed > 3,
        "it stayed for {stayed} looks beside the display"
    );
    assert_eq!(
        heard(&beside.lid),
        [true],
        "given back once the display was gone"
    );
    assert!(!beside.is_marked());
}

const SWITCH: &str = "lid_closed";
const KNOW_THE_SWITCH: [&str; 11] = [
    "ade-core/src/prefs.rs",
    "ade-host/src/awake.rs",
    "ade-host/src/queue/begin.rs",
    "ade-host/src/queue/lid.rs",
    "ade-host/src/queue/mod.rs",
    "ade-host/src/serve.rs",
    "ade-host/src/wire/said.rs",
    "ade-ui/src/cockpit/lid.rs",
    "ade-ui/src/new_task/told.rs",
    "ade-ui/src/settings/lid.rs",
    "ade-ui/src/terminals/agents.rs",
];
const TURNS_THE_SWITCH: &str = "ade-ui/src/settings/lid.rs";
const REACH_THE_KERNEL: [&str; 2] = ["ade-host/src/awake/lid/mac.rs", "ade-host/src/main.rs"];

fn sources_in(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let is_a_test = path.ends_with("tests.rs") || path.ends_with("tests");
        if path.is_dir() && !is_a_test {
            sources_in(&path, found);
        } else if path.extension().is_some_and(|end| end == "rs") && !is_a_test {
            found.push(path);
        }
    }
}

fn that_say(word: &str) -> BTreeSet<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = BTreeSet::new();
    for one in fs::read_dir(crates).unwrap() {
        let source = one.unwrap().path().join("src");
        let mut files = Vec::new();
        if source.is_dir() {
            sources_in(&source, &mut files);
        }
        for file in files {
            if fs::read_to_string(&file).unwrap().contains(word) {
                let name = file.strip_prefix(crates).unwrap().display().to_string();
                found.insert(name);
            }
        }
    }
    found
}

#[test]
fn only_the_click_in_settings_turns_the_switch_and_only_the_host_program_holds_the_real_lid() {
    let named = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(that_say(SWITCH), named(&KNOW_THE_SWITCH));
    let turns = ["lid_closed = ", "lid_closed: true"];
    let turning = turns.map(that_say).into_iter().flatten();
    assert_eq!(turning.collect::<BTreeSet<_>>(), named(&[TURNS_THE_SWITCH]));
    assert_eq!(that_say("MacLid"), {
        let mut all: BTreeSet<String> = named(&REACH_THE_KERNEL);
        all.extend(named(&[
            "ade-host/src/awake.rs",
            "ade-host/src/awake/lid.rs",
            "ade-host/src/lib.rs",
        ]));
        all
    });
    assert_eq!(
        that_say("Box::new(MacLid)"),
        named(&["ade-host/src/main.rs"])
    );
}
