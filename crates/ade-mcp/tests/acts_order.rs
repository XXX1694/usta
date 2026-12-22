#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ade_devices::{Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{Listed, Machine, News};
use serde_json::json;
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::TryRecvError;

use support::desk::{Desk, all, desk};

type Told = Arc<Mutex<Option<Receiver<News>>>>;

struct Witness {
    turn: Arc<Mutex<()>>,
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
        let _turn = self.turn.lock().unwrap();
        if let Some(news) = self.told.lock().unwrap().as_mut() {
            let began = matches!(news.try_recv(), Ok(News::Began(_)));
            let open = matches!(news.try_recv(), Err(TryRecvError::Empty));
            self.seen.lock().unwrap().push(began && open);
        }
        Ok(())
    }

    fn type_text(&mut self, text: &str, _: Option<&str>) -> Result<(), DeviceError> {
        Err(DeviceError::Refused(format!(
            "input text {text} went wrong"
        )))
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
    turn: Arc<Mutex<()>>,
    told: Told,
    seen: Arc<Mutex<Vec<bool>>>,
}

impl Machine for Witnesses {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        Ok(Box::new(Witness {
            turn: Arc::clone(&self.turn),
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

const NOT_TYPED: &str = "It could not be typed. Read the screen again with \
                         get_accessibility_tree, then try once more.";

#[test]
fn an_error_does_not_give_away_what_was_typed() {
    let desk = desk(Arc::new(Witnesses::default()), "android:witness");
    let mut news = desk.screen().news();
    let failed = desk.call("device_type", json!({ "text": "hunter2" }));
    assert!(failed.failed);
    assert_eq!(failed.text, NOT_TYPED);
    let told = all(&mut news);
    assert!(matches!(&told[1], News::Failed { why, .. } if !why.contains("hunter2")));
}

#[test]
fn an_act_in_line_for_the_device_waits_when_the_person_takes_it_meanwhile() {
    let machine = Arc::new(Witnesses::default());
    let turn = Arc::clone(&machine.turn);
    let desk = desk(machine, "android:witness");
    let mut news = desk.screen().news();
    let hold = desk.screen().live().hold().clone();
    let at_work = turn.lock().unwrap();
    std::thread::scope(|agents| {
        let taps = || desk.call("device_tap", json!({ "x": 1, "y": 2 }));
        let first = agents.spawn(taps);
        while !matches!(news.try_recv(), Ok(News::Began(_))) {
            std::thread::sleep(Duration::from_millis(1));
        }
        let second = agents.spawn(taps);
        std::thread::sleep(Duration::from_millis(60));
        hold.take_over();
        drop(at_work);
        assert!(!first.join().unwrap().failed, "what began is finished");
        std::thread::sleep(Duration::from_millis(60));
        assert!(matches!(all(&mut news)[..], [News::Landed { act: 1 }]));
        hold.give_back();
        assert!(!second.join().unwrap().failed);
    });
    assert!(matches!(all(&mut news)[0], News::Began(_)));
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
