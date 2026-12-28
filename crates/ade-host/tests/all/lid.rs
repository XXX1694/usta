use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, LidHold, QueueDo, QueueRules, TaskSession, WindowId, wire};
use ade_host::parent::{Watched, Worker, watches_beside};
use ade_host::wire::Outfit;
use ade_host::wire::{ToHost, ToWindow};
use ade_host::{Lid, READY, gives_the_lid_back};

use crate::house::{House, PretendedLid};
use crate::window::PATIENCE;
use crate::yard::{Yard, outfit};

async fn the_queue_says(yard: &mut Yard, what: &str, is_so: impl Fn(&QueueRules) -> bool) {
    let hears = async {
        loop {
            let ToWindow::Event(written) = yard.window.hears().await else {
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

async fn somebody_works(yard: &mut Yard, number: u64) {
    let mut session = TaskSession::new("shop", "", "/work/shop");
    session.agent_status = AgentStatus::Working;
    let written = wire::write(&BusEvent::Session(Arc::new(session))).unwrap();
    yard.window.says(ToHost::Publish(number, written)).await;
}

async fn the_switch_is(yard: &mut Yard, lid_closed: bool) {
    let outfit = Outfit {
        lid_closed,
        ..outfit(yard.house.folder.path())
    };
    yard.window.says(ToHost::Outfit(outfit)).await;
}

fn heard(lid: &PretendedLid) -> Vec<bool> {
    lid.heard.lock().unwrap().clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_switch_of_a_window_holds_the_lid_while_an_agent_works_and_off_gives_it_back() {
    let mut yard = Yard::opens().await;
    let lid = yard.house.lid.clone();
    somebody_works(&mut yard, 1).await;
    yard.asks(QueueDo::Pause).await;
    the_queue_says(&mut yard, "the pause", |rules| rules.paused).await;
    assert_eq!(
        heard(&lid),
        Vec::<bool>::new(),
        "an agent works, nobody switched it on"
    );

    the_switch_is(&mut yard, true).await;
    let holds = |rules: &QueueRules| rules.lid == LidHold::Holds;
    the_queue_says(&mut yard, "the lid to be held", holds).await;
    assert_eq!(heard(&lid), [false]);

    the_switch_is(&mut yard, false).await;
    let rests = |rules: &QueueRules| rules.lid == LidHold::Rests;
    the_queue_says(&mut yard, "the lid to be given back", rests).await;
    assert_eq!(heard(&lid), [false, true]);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_switch_is_kept_over_a_new_host_and_a_host_that_leaves_gives_the_lid_back() {
    let mut yard = Yard::opens().await;
    let (lid, shop) = (yard.house.lid.clone(), yard.shop.clone());
    the_switch_is(&mut yard, true).await;
    yard.asks(QueueDo::Pause).await;
    the_queue_says(&mut yard, "the pause", |rules| rules.paused).await;
    assert_eq!(heard(&lid), Vec::<bool>::new(), "nobody works yet");
    somebody_works(&mut yard, 1).await;
    the_queue_says(&mut yard, "the lid", |rules| rules.lid == LidHold::Holds).await;

    let Yard { house, window, .. } = yard;
    drop(window);
    let folder = house.stops().await;
    let begun = std::time::Instant::now();
    while heard(&lid) != [false, true] {
        assert!(begun.elapsed() < PATIENCE, "given back: {:?}", heard(&lid));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let house = House::keeping(folder).await;
    let mut window = house.lets_in(WindowId::new()).await;
    let mut session = TaskSession::new("shop", "", "/work/shop");
    session.agent_status = AgentStatus::Working;
    let written = wire::write(&BusEvent::Session(Arc::new(session))).unwrap();
    window.says(ToHost::Publish(1, written)).await;
    let begun = std::time::Instant::now();
    while heard(&house.lid) != [false] {
        assert!(begun.elapsed() < PATIENCE, "no window said it again");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    drop(shop);
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_watches_a_worker_is_told_when_it_was_killed() {
    let folder = tempfile::tempdir().unwrap();
    let (mark, was) = (folder.path().join("lid-held"), folder.path().join("was"));
    std::fs::write(&mark, "1").unwrap();
    let dies_once = format!(
        "[ -e '{was}' ] && exit 0; : > '{was}'; printf '{ready}'; kill -9 $$",
        was = was.display(),
        ready = char::from(READY)
    );
    let words = [OsString::from("-c"), OsString::from(dies_once)];
    let lid = PretendedLid::default();
    let (seen, mut given) = (Mutex::new(Vec::new()), lid.clone());
    let sees = |worker| {
        if worker == Worker::Ended {
            seen.lock()
                .unwrap()
                .push(gives_the_lid_back(folder.path(), &mut given));
        }
    };
    let watched = watches_beside(Path::new("/bin/sh"), &words, || {}, sees).await;
    assert_eq!(watched.unwrap(), Watched::LeftInOrder);
    assert_eq!(
        *seen.lock().unwrap(),
        [true, false],
        "after the kill, and after the end"
    );
    assert_eq!(heard(&lid), [true]);
    assert!(!mark.exists());
    assert_eq!(given.brings_sleep(), Some(true));
}

const SWITCH: &str = "lid_closed";
const KNOW_THE_SWITCH: [&str; 9] = [
    "ade-core/src/prefs.rs",
    "ade-host/src/awake.rs",
    "ade-host/src/queue/lid.rs",
    "ade-host/src/queue/mod.rs",
    "ade-host/src/serve.rs",
    "ade-host/src/wire/said.rs",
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
