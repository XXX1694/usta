#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_core::{EventBus, SessionId};
use ade_devices::live::State;
use ade_devices::{Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{Asked, Listed, Machine, Reply, ScreenView, Toolbox};
use serde_json::{Value, json};
use tempfile::TempDir;

use support::phones::{ANOTHER, BOOTED_BY_USTA, Log, Phones, SAME_BY_SERIAL};

struct Two {
    toolbox: Toolbox,
    first: SessionId,
    second: SessionId,
    _home: TempDir,
}

impl Two {
    fn on(machine: Arc<dyn Machine>) -> Self {
        let home = TempDir::new().unwrap();
        Self {
            toolbox: Toolbox::on(EventBus::new(256), home.path(), machine),
            first: SessionId::new(),
            second: SessionId::new(),
            _home: home,
        }
    }

    fn call(&self, session: SessionId, tool: &str, arguments: Value) -> Reply {
        self.toolbox.answer_now(&Asked {
            session,
            tool: tool.to_owned(),
            arguments,
            tool_use: None,
        })
    }

    fn starts(&self, session: SessionId, device: &str) {
        let started = self.call(session, "device_start", json!({ "device": device }));
        assert!(!started.failed, "{}", started.text);
    }

    fn screen(&self, session: SessionId) -> ScreenView {
        self.toolbox.viewport(session).screens().remove(0)
    }
}

fn on_one_phone() -> (Two, Log) {
    let (phones, _finish, _begun) = Phones::new();
    let log = phones.log.clone();
    let two = Two::on(phones);
    two.starts(two.first, BOOTED_BY_USTA);
    two.starts(two.second, SAME_BY_SERIAL);
    log.taken();
    (two, log)
}

const TAP: &str = "device_tap";
const TREE: &str = "get_accessibility_tree";

fn at_a_point() -> Value {
    json!({ "x": 1, "y": 2 })
}

#[test]
fn taking_over_in_one_session_holds_back_the_agent_of_the_other() {
    let (two, log) = on_one_phone();
    two.screen(two.first).live().hold().take_over();

    assert!(two.screen(two.second).live().hold().is_held());
    let tapped = two.call(two.second, TAP, at_a_point());

    assert!(tapped.failed, "{}", tapped.text);
    assert!(tapped.text.contains("The person is using this device"));
    assert!(log.taken().is_empty());

    two.screen(two.second).live().hold().give_back();
    assert!(!two.call(two.first, TAP, at_a_point()).failed);
}

#[test]
fn a_device_is_shut_down_when_the_last_session_lets_go_of_it() {
    let (two, log) = on_one_phone();
    let watched = two.screen(two.second);

    assert!(!two.call(two.first, "device_stop", json!({})).failed);

    assert!(log.taken().is_empty(), "the other session still uses it");
    let state = watched.live().status().borrow().state.clone();
    assert!(!matches!(state, State::Closed(_)), "{state:?}");
    assert!(!two.call(two.second, TAP, at_a_point()).failed);
    log.taken();

    two.toolbox.close(two.second);

    assert_eq!(log.taken(), ["shut down emulator-5554"]);
    let state = watched.live().status().borrow().state.clone();
    assert!(matches!(state, State::Closed(_)), "{state:?}");
}

#[test]
fn a_device_that_lost_all_its_sessions_starts_anew() {
    let (two, log) = on_one_phone();
    two.toolbox.close(two.first);
    two.toolbox.close(two.second);
    log.taken();

    two.starts(two.first, BOOTED_BY_USTA);

    assert!(!two.call(two.first, TAP, at_a_point()).failed);
    let state = two.screen(two.first).live().status().borrow().state.clone();
    assert!(!matches!(state, State::Closed(_)), "{state:?}");
    assert_eq!(
        log.taken(),
        [
            format!("start {BOOTED_BY_USTA}"),
            "tap emulator-5554 1,2".to_owned()
        ]
    );
}

#[test]
fn what_one_session_read_is_old_once_the_other_read_or_moved_the_screen() {
    let (two, log) = on_one_phone();
    let by_reference = || json!({ "ref": "e1" });
    assert!(!two.call(two.first, TREE, json!({})).failed);
    assert!(!two.call(two.second, TAP, at_a_point()).failed);
    log.taken();

    let refused = two.call(two.first, TAP, by_reference());

    assert!(refused.failed);
    assert!(
        refused.text.contains("Another session") && refused.text.contains(TREE),
        "{}",
        refused.text
    );
    assert!(log.taken().is_empty());

    assert!(!two.call(two.first, TREE, json!({})).failed);
    assert!(!two.call(two.first, TAP, by_reference()).failed);
    assert!(!two.call(two.second, TREE, json!({})).failed);
    assert!(two.call(two.first, TAP, by_reference()).failed);
}

#[test]
fn devices_of_different_kinds_and_names_stay_apart() {
    let (phones, _finish, _begun) = Phones::new();
    let two = Two::on(phones);
    two.starts(two.first, BOOTED_BY_USTA);
    two.starts(two.second, ANOTHER);
    two.screen(two.first).live().hold().take_over();

    assert!(!two.screen(two.second).live().hold().is_held());
    assert!(!two.call(two.second, TAP, at_a_point()).failed);
}

struct Slow {
    log: Arc<Mutex<Vec<&'static str>>>,
    is_on: Arc<Mutex<bool>>,
}

struct SlowPhone {
    log: Arc<Mutex<Vec<&'static str>>>,
    is_on: Arc<Mutex<bool>>,
    lent: bool,
}

const SLOW: Duration = Duration::from_millis(200);

impl Machine for Slow {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        let lent = !*self.is_on.lock().unwrap();
        if lent {
            self.log.lock().unwrap().push("boot");
            std::thread::sleep(SLOW);
            *self.is_on.lock().unwrap() = true;
        }
        Ok(Box::new(SlowPhone {
            log: Arc::clone(&self.log),
            is_on: Arc::clone(&self.is_on),
            lent,
        }))
    }
}

impl Device for SlowPhone {
    fn platform(&self) -> &'static str {
        "ios"
    }

    fn label(&self) -> String {
        "0A1B".to_owned()
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        Ok(Node::new("screen"))
    }

    fn tap(&mut self, _: &Target) -> Result<(), DeviceError> {
        if *self.is_on.lock().unwrap() {
            return Ok(());
        }
        Err(DeviceError::Refused("it is off".to_owned()))
    }

    fn type_text(&mut self, _: &str, _: Option<&str>) -> Result<(), DeviceError> {
        Ok(())
    }

    fn key(&mut self, _: Key) -> Result<(), DeviceError> {
        Ok(())
    }

    fn swipe(&mut self, _: (i32, i32), _: (i32, i32)) -> Result<(), DeviceError> {
        Ok(())
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        Ok(support::picture(1))
    }

    fn lent(&self) -> bool {
        self.lent
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        if self.lent {
            self.log.lock().unwrap().push("shut down");
            std::thread::sleep(SLOW);
            *self.is_on.lock().unwrap() = false;
        }
        Ok(())
    }
}

fn noted(log: &Mutex<Vec<&'static str>>) -> Vec<&'static str> {
    log.lock().unwrap().clone()
}

#[test]
fn two_sessions_that_start_one_simulator_at_once_boot_it_once() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let two = Two::on(Arc::new(Slow {
        log: Arc::clone(&log),
        is_on: Arc::default(),
    }));
    std::thread::scope(|agents| {
        agents.spawn(|| two.starts(two.first, "ios:0A1B"));
        agents.spawn(|| two.starts(two.second, "ios:0a1b"));
    });
    assert_eq!(noted(&log), ["boot"]);

    std::thread::scope(|agents| {
        agents.spawn(|| two.toolbox.close(two.first));
        agents.spawn(|| two.toolbox.close(two.second));
    });
    assert_eq!(noted(&log), ["boot", "shut down"]);
}

#[test]
fn a_start_during_the_last_goodbye_waits_and_boots_again() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let two = Two::on(Arc::new(Slow {
        log: Arc::clone(&log),
        is_on: Arc::default(),
    }));
    two.starts(two.first, "ios:0A1B");
    std::thread::scope(|agents| {
        agents.spawn(|| two.toolbox.close(two.first));
        while log.lock().unwrap().len() < 2 {
            std::thread::sleep(Duration::from_millis(1));
        }
        two.starts(two.second, "ios:0A1B");
    });

    assert_eq!(noted(&log), ["boot", "shut down", "boot"]);
    assert!(!two.call(two.second, TAP, at_a_point()).failed);
}
