#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ade_bridge::Tools;
use ade_core::{BusEvent, BusRecv, EventBus, SessionId, TracePayload};
use ade_devices::live::{Phase, Place, Touch};
use ade_devices::{DEMO_PHONE, Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{
    Asked, Caller, Deed, DemoMachine, Listed, Machine, News, Reply, ScreenView, Toolbox,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::TryRecvError;

type Told = Arc<Mutex<Option<Receiver<News>>>>;

struct Desk {
    toolbox: Toolbox,
    session: SessionId,
    bus: EventBus,
    _home: TempDir,
}

fn desk(machine: Arc<dyn Machine>, device: &str) -> Desk {
    let home = TempDir::new().unwrap();
    let bus = EventBus::new(4_096);
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let session = SessionId::new();
    toolbox.hand_over(session, device).unwrap();
    Desk {
        toolbox,
        session,
        bus,
        _home: home,
    }
}

fn phone() -> Desk {
    desk(Arc::new(DemoMachine::default()), DEMO_PHONE)
}

impl Desk {
    fn call(&self, tool: &str, arguments: Value) -> Reply {
        self.call_as(None, tool, arguments)
    }

    fn call_as(&self, tool_use: Option<&str>, tool: &str, arguments: Value) -> Reply {
        self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: tool.to_owned(),
            arguments,
            tool_use: tool_use.map(str::to_owned),
        })
    }

    fn screen(&self) -> ScreenView {
        self.toolbox.viewport(self.session).screens().remove(0)
    }
}

fn all(news: &mut Receiver<News>) -> Vec<News> {
    std::iter::from_fn(|| news.try_recv().ok()).collect()
}

fn said(news: &[News]) -> Vec<String> {
    news.iter()
        .filter_map(|news| match news {
            News::Began(act) => Some(act.words.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_run_on_the_phone_is_told_with_places_and_a_few_words() {
    let desk = phone();
    let mut news = desk.screen().news();
    desk.call("open_app", json!({ "target": "app.harbor.expenses" }));
    desk.call("get_accessibility_tree", json!({}));
    desk.call(
        "device_type",
        json!({ "ref": "e2", "text": "anya@harbor.example" }),
    );
    desk.call("verify_begin", json!({ "name": "sign in" }));
    let check = json!({ "name": "Face ID is offered", "passed": true });
    desk.call("verify_check", check);
    desk.call("device_tap", json!({ "ref": "e6" }));
    let swipe = json!({ "from_x": 201, "from_y": 700, "to_x": 201, "to_y": 262 });
    desk.call("device_swipe", swipe);
    let missing = desk.call("device_tap", json!({ "ref": "e99" }));
    assert!(missing.failed);

    let told = all(&mut news);
    assert_eq!(
        said(&told),
        [
            "Open app.harbor.expenses",
            "Read the screen",
            "Type anya@harbor.example",
            "Face ID is offered",
            "Tap Use Face ID",
            "Swipe up",
            "Tap"
        ]
    );
    let acts: Vec<_> = told
        .iter()
        .filter_map(|news| match news {
            News::Began(act) => Some(act.clone()),
            _ => None,
        })
        .collect();
    assert!(
        acts.iter()
            .all(|act| act.screen == DEMO_PHONE && act.proven)
    );
    let face_id = acts[4].area.unwrap();
    assert!((face_id.center().x - 0.5).abs() < 0.01);
    assert!((face_id.center().y - 0.793).abs() < 0.01);
    assert_eq!(acts[3].deed, Deed::Check { passed: true });
    let Deed::Swipe { ends: Some(ends) } = acts[5].deed else {
        panic!("the swipe has no ends");
    };
    assert!((ends.0.y - 0.8).abs() < 0.01 && (ends.1.y - 0.3).abs() < 0.01);
    let ends = told
        .iter()
        .filter(|news| matches!(news, News::Landed { .. }));
    assert_eq!(ends.count(), 6);
    let Some(News::Failed { why, .. }) = told.last() else {
        panic!("the last one failed");
    };
    assert!(why.contains("e99"));
}

#[test]
fn a_password_is_told_to_nobody() {
    let desk = phone();
    let mut news = desk.screen().news();
    let mut steps = desk.bus.subscribe();
    desk.call("get_accessibility_tree", json!({}));
    let typed = |arguments| desk.call("device_type", arguments);
    assert!(!typed(json!({ "ref": "e3", "text": "correct horse" })).failed);
    desk.call("device_tap", json!({ "ref": "e3" }));
    assert!(!typed(json!({ "text": "battery staple" })).failed);

    let told = format!("{:?}", all(&mut news));
    assert!(told.contains("Type password ••••"), "{told}");
    assert!(
        !told.contains("horse") && !told.contains("staple"),
        "{told}"
    );
    let mut details = Vec::new();
    while let Some(BusRecv::Event(BusEvent::Trace(step))) = steps.try_recv() {
        if let TracePayload::Device { detail, .. } = &step.payload {
            details.push(format!("{detail} {}", step.summary));
        }
    }
    let details = details.join("\n");
    assert!(details.contains("password ••••"), "{details}");
    assert!(!details.contains("horse") && !details.contains("staple"));
}

#[test]
fn the_agent_that_calls_is_named_by_its_call_also_when_the_proof_is_late() {
    let desk = phone();
    let mut news = desk.screen().news();
    let by = |agent: &str| Caller {
        agent: Some(agent.to_owned()),
        kind: Some("qa".to_owned()),
    };
    let heard = |call, agent| Tools::heard(&desk.toolbox, desk.session, call, by(agent));
    heard("toolu_1", "a1");
    desk.call_as(Some("toolu_1"), "get_accessibility_tree", json!({}));
    desk.call_as(Some("toolu_2"), "device_tap", json!({ "ref": "e6" }));
    heard("toolu_2", "b2");
    desk.call("device_key", json!({ "key": "enter" }));

    let told = all(&mut news);
    let began: Vec<_> = told
        .iter()
        .filter_map(|news| match news {
            News::Began(act) => Some((act.id, act.by.agent.clone(), act.proven)),
            _ => None,
        })
        .collect();
    assert_eq!(
        began,
        [
            (1, Some("a1".to_owned()), true),
            (2, None, false),
            (3, None, true)
        ]
    );
    let late = News::By {
        act: 2,
        by: by("b2"),
    };
    assert!(told.contains(&late));
}

#[test]
fn while_the_person_has_the_screen_acts_wait_and_are_refused_in_words() {
    let desk = phone();
    let screen = desk.screen();
    desk.call("get_accessibility_tree", json!({}));
    screen.live().hold().take_over();
    let started = Instant::now();
    let refused = desk.call("device_tap", json!({ "ref": "e6" }));
    assert!(refused.failed && started.elapsed() > Duration::from_secs(3));
    assert!(
        refused.text.contains("The person is using this device now"),
        "{}",
        refused.text
    );
    let tree = desk.call("get_accessibility_tree", json!({}));
    assert!(!tree.failed && tree.text.contains("Use Face ID"));

    let freed = screen.live().hold().clone();
    let gives_back = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(60));
        freed.give_back();
    });
    let started = Instant::now();
    let tapped = desk.call("device_tap", json!({ "ref": "e6" }));
    assert!(!tapped.failed, "{}", tapped.text);
    assert!(started.elapsed() < Duration::from_secs(2));
    gives_back.join().unwrap();
}

#[test]
fn after_the_person_touched_it_the_agent_has_to_look_again() {
    let desk = phone();
    let screen = desk.screen();
    desk.call("get_accessibility_tree", json!({}));
    for phase in [Phase::Down, Phase::Up] {
        let touch = Touch::one(phase, Place::MIDDLE);
        let hand = screen.live().hand();
        hand.send(ade_devices::live::Act::Touch(touch));
    }
    screen.live().hold().give_back();
    let stale = desk.call("device_tap", json!({ "ref": "e6" }));
    assert!(stale.failed);
    assert!(stale.text.contains("Read it again"), "{}", stale.text);
    desk.call("get_accessibility_tree", json!({}));
    assert!(!desk.call("device_tap", json!({ "ref": "e2" })).failed);
}

struct Witness {
    told: Told,
    seen: Arc<Mutex<Vec<bool>>>,
}

impl Device for Witness {
    fn platform(&self) -> &'static str {
        "android"
    }

    fn label(&self) -> String {
        "witness".to_owned()
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        Ok(Node::new("screen"))
    }

    fn tap(&mut self, _: &Target) -> Result<(), DeviceError> {
        if let Some(news) = self.told.lock().unwrap().as_mut() {
            let began = matches!(news.try_recv(), Ok(News::Began(_)));
            let open = matches!(news.try_recv(), Err(TryRecvError::Empty));
            self.seen.lock().unwrap().push(began && open);
        }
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
        Ok(support::picture(1))
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        Ok(())
    }
}

#[derive(Default)]
struct Witnesses {
    told: Told,
    seen: Arc<Mutex<Vec<bool>>>,
}

impl Machine for Witnesses {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        Ok(Box::new(Witness {
            told: Arc::clone(&self.told),
            seen: Arc::clone(&self.seen),
        }))
    }
}

#[test]
fn an_act_is_told_before_the_device_is_called_and_closed_after() {
    let machine = Arc::new(Witnesses::default());
    let (told, seen) = (Arc::clone(&machine.told), Arc::clone(&machine.seen));
    let desk = desk(machine, "android:witness");
    *told.lock().unwrap() = Some(desk.screen().news());
    let mut news = desk.screen().news();
    desk.call("device_tap", json!({ "x": 1, "y": 2 }));
    assert_eq!(*seen.lock().unwrap(), [true]);
    assert!(matches!(
        all(&mut news)[..],
        [News::Began(_), News::Landed { .. }]
    ));
}

fn median_call(desk: &Desk) -> Duration {
    let mut took: Vec<Duration> = (0..2_000)
        .map(|_| {
            let started = Instant::now();
            desk.call("device_tap", json!({ "x": 1, "y": 2 }));
            started.elapsed()
        })
        .collect();
    took.sort();
    took[took.len() / 2]
}

#[test]
fn a_listener_that_never_listens_costs_the_call_nothing() {
    let desk = desk(Arc::new(Witnesses::default()), "android:witness");
    let alone = median_call(&desk);
    let mut deaf: Vec<Receiver<News>> = (0..8).map(|_| desk.screen().news()).collect();
    let watched = median_call(&desk);
    println!("PERF tap alone={alone:?} with_8_deaf_listeners={watched:?}");
    assert!(watched < alone * 3 + Duration::from_micros(50));
    assert!(watched < Duration::from_millis(1), "{watched:?}");
    assert!(matches!(deaf[0].try_recv(), Err(TryRecvError::Lagged(_))));
}
