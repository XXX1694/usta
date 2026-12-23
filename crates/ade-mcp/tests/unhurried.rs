#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{EventBus, SessionId};
use ade_devices::live::Live;
use ade_devices::{Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{Asked, Listed, Machine, Reply, Toolbox};
use serde_json::{Value, json};
use support::harbor::{ONE, TWO, pier};
use tempfile::TempDir;

const SLOW: &str = "android:emulator-5554";
const QUICK: &str = "android:emulator-5556";
const SOON: Duration = Duration::from_secs(5);

type Gate = Arc<Mutex<Option<Receiver<()>>>>;

fn waits(gate: &Gate) {
    let shut = gate.lock().unwrap().take();
    if let Some(shut) = shut {
        let _ = shut.recv();
    }
}

struct Slow {
    serial: String,
    opening: Gate,
    tapping: Gate,
}

impl Device for Slow {
    fn platform(&self) -> &'static str {
        "android"
    }

    fn label(&self) -> String {
        self.serial.clone()
    }

    fn live(&self) -> Option<Live> {
        if format!("android:{}", self.serial) == SLOW {
            waits(&self.opening);
        }
        None
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        Ok(Node::new("screen"))
    }

    fn tap(&mut self, _: &Target) -> Result<(), DeviceError> {
        waits(&self.tapping);
        Ok(())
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
        Err(DeviceError::TimedOut("the screenshot".to_owned()))
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        Ok(())
    }
}

#[derive(Default)]
struct Two {
    opening: Gate,
    tapping: Gate,
}

impl Machine for Two {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        Ok(Box::new(Slow {
            serial: device.trim_start_matches("android:").to_owned(),
            opening: Arc::clone(&self.opening),
            tapping: Arc::clone(&self.tapping),
        }))
    }
}

struct Scene {
    toolbox: Toolbox,
    session: SessionId,
    _home: TempDir,
}

impl Scene {
    fn on(machine: Two) -> Self {
        let home = TempDir::new().unwrap();
        Self {
            toolbox: Toolbox::on(EventBus::new(256), home.path(), Arc::new(machine)),
            session: SessionId::new(),
            _home: home,
        }
    }

    fn calls(&self, tool: &'static str, arguments: Value) -> Receiver<Reply> {
        let (tell, told) = channel();
        let (toolbox, session) = (self.toolbox.clone(), self.session);
        thread::spawn(move || {
            let _ = tell.send(toolbox.answer_now(&Asked {
                session,
                tool: tool.to_owned(),
                arguments,
                tool_use: None,
            }));
        });
        told
    }
}

fn gate(on: &Gate) -> Sender<()> {
    let (open, shut) = channel();
    *on.lock().unwrap() = Some(shut);
    open
}

fn until_someone_waits_at(gate: &Gate) {
    let begun = Instant::now();
    while gate.lock().unwrap().is_some() {
        assert!(begun.elapsed() < SOON, "nobody came to the gate");
        thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_device_that_opens_its_screen_slowly_holds_back_no_other() {
    let two = Two::default();
    let gate_of_the_slow = Arc::clone(&two.opening);
    let open = gate(&two.opening);
    let scene = Scene::on(two);
    let slow = scene.calls("device_start", json!({ "device": SLOW }));
    until_someone_waits_at(&gate_of_the_slow);

    let quick = scene.calls("device_start", json!({ "device": QUICK }));
    let started = quick.recv_timeout(SOON);
    let tapped = scene.calls("device_tap", json!({ "x": 1, "y": 1, "device": QUICK }));
    let tapped = tapped.recv_timeout(SOON);
    open.send(()).unwrap();

    assert!(!started.expect("a start waited for another device").failed);
    assert!(!tapped.expect("a tap waited for another device").failed);
    assert!(!slow.recv_timeout(SOON).unwrap().failed);
}

#[test]
fn a_device_that_is_at_work_holds_back_the_start_of_no_other() {
    let two = Two::default();
    let gate_of_the_tap = Arc::clone(&two.tapping);
    let scene = Scene::on(two);
    let first = scene.calls("device_start", json!({ "device": SLOW }));
    assert!(!first.recv_timeout(SOON).unwrap().failed);
    let open = gate(&gate_of_the_tap);
    let slow = scene.calls("device_tap", json!({ "x": 1, "y": 1 }));
    until_someone_waits_at(&gate_of_the_tap);

    let started = scene.calls("device_start", json!({ "device": QUICK }));
    let started = started.recv_timeout(SOON);
    open.send(()).unwrap();

    assert!(!started.expect("a start waited for a tap elsewhere").failed);
    assert!(!slow.recv_timeout(SOON).unwrap().failed);
}

#[test]
fn a_phone_that_goes_off_slowly_holds_back_no_other_lane() {
    let pier = pier();
    let file = pier.file("wait");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let text = "version = 1\nname = \"Wait\"\n\n[apps]\nios = \"kz.harbor.app\"\n\n\
                [[steps]]\nwait = 0.01\n";
    std::fs::write(file, text).unwrap();
    let (open, shut) = channel();
    *pier.weather.stopping.lock().unwrap() = Some(shut);
    pier.told(
        "scenario_run",
        json!({ "name": "Wait", "devices": [ONE, TWO] }),
    );

    let is_off = |phone: &str| pier.notes(phone).contains(&"stop".to_owned());
    let begun = Instant::now();
    while !(is_off(ONE) && is_off(TWO)) && begun.elapsed() < SOON {
        thread::sleep(Duration::from_millis(5));
    }
    let both = is_off(ONE) && is_off(TWO);
    open.send(()).unwrap();
    assert!(both, "a lane waited until the phone of another was off");
}
