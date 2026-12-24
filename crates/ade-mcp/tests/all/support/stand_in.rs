use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ade_devices::live::{Area, Feed, Grip, Live, Memory, Picture, Source};
use ade_devices::{Bounds, Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{Listed, Machine};
use serde_json::json;

use super::desk::{Desk, desk};

pub const PHONE: &str = "android:stand-in";

pub const FOUND: Area = Area {
    left: 0.1,
    top: 0.2,
    width: 0.3,
    height: 0.1,
};

#[derive(Default)]
pub struct Stage {
    pub pages: Mutex<VecDeque<Node>>,
    pub log: Mutex<Vec<String>>,
    pub plays_a_film: AtomicBool,
    pub breaks: AtomicBool,
    pub comes_late: AtomicBool,
    pub tree_comes_first: AtomicBool,
    pub knows_places: AtomicBool,
    pub loads: AtomicUsize,
    feed: Mutex<Option<Feed>>,
}

struct Phone {
    stage: Arc<Stage>,
    live: Live,
}

fn shade(feed: &Feed, shade: u8) {
    let memory = Memory::holding(&vec![shade; 40 * 80 * 4]).unwrap();
    feed.show(Picture::rgba(Arc::new(memory), (40, 80), 160).unwrap());
}

impl Phone {
    fn acts(&self, words: String) {
        self.stage.log.lock().unwrap().push(words);
        if self.stage.comes_late.load(Ordering::SeqCst) {
            let stage = Arc::clone(&self.stage);
            thread::spawn(move || {
                let tree_first = stage.tree_comes_first.load(Ordering::SeqCst);
                thread::sleep(Duration::from_millis(if tree_first { 100 } else { 500 }));
                stage.pages.lock().unwrap().pop_front();
                if tree_first {
                    thread::sleep(Duration::from_millis(500));
                    stage.log.lock().unwrap().push("moves".to_owned());
                }
                let feed = stage.feed.lock().unwrap().clone().unwrap();
                shade(&feed, 180);
            });
            return;
        }
        let mut pages = self.stage.pages.lock().unwrap();
        if pages.len() > 1 {
            pages.pop_front();
        }
        let feed = self.stage.feed.lock().unwrap().clone().unwrap();
        if self.stage.plays_a_film.load(Ordering::SeqCst) {
            thread::spawn(move || {
                for step in 0..200_u8 {
                    shade(&feed, step.wrapping_mul(40));
                    thread::sleep(Duration::from_millis(15));
                }
            });
        } else {
            shade(&feed, pages.len() as u8 * 30);
        }
    }
}

impl Device for Phone {
    fn platform(&self) -> &'static str {
        "android"
    }

    fn label(&self) -> String {
        "stand-in".to_owned()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        self.acts(format!("open {target}"));
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        self.stage.log.lock().unwrap().push("read".to_owned());
        if self.stage.breaks.load(Ordering::SeqCst) {
            return Err(DeviceError::TimedOut("the reader".to_owned()));
        }
        Ok(self.stage.pages.lock().unwrap()[0].clone())
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.acts(match target {
            Target::Element(reference) => format!("tap {reference}"),
            Target::Point { x, y } => format!("tap {x},{y}"),
        });
        Ok(())
    }

    fn type_text(&mut self, text: &str, _: Option<&str>) -> Result<(), DeviceError> {
        self.acts(format!("type {text}"));
        Ok(())
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.acts(format!("key {}", key.name()));
        Ok(())
    }

    fn swipe(&mut self, _: (i32, i32), _: (i32, i32)) -> Result<(), DeviceError> {
        self.acts("swipe".to_owned());
        Ok(())
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        Err(DeviceError::Refused("no picture is needed".to_owned()))
    }

    fn live(&self) -> Option<Live> {
        Some(self.live.clone())
    }

    fn locate(&mut self, target: &Target) -> Option<Area> {
        let knows = self.stage.knows_places.load(Ordering::SeqCst);
        knows.then_some(FOUND).or_else(|| self.place_of(target))
    }

    fn is_loading(&mut self) -> bool {
        let left = |left: usize| left.checked_sub(1);
        let loads = &self.stage.loads;
        loads
            .try_update(Ordering::SeqCst, Ordering::SeqCst, left)
            .is_ok()
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        let Target::Element(reference) = target else {
            return None;
        };
        let log = self.stage.log.lock().unwrap();
        log.contains(&format!("tap {reference}")).then_some(FOUND)
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        Ok(())
    }
}

struct Drawer(Arc<Stage>);

impl Machine for Drawer {
    fn list(&self) -> Vec<Listed> {
        vec![Listed::ready(PHONE, "a stand-in")]
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        let source = Source::best("stand-in", Grip::default());
        let (live, feed) = Live::open("", source, |_, _| Ok(()));
        shade(&feed, 5);
        *self.0.feed.lock().unwrap() = Some(feed);
        Ok(Box::new(Phone {
            stage: Arc::clone(&self.0),
            live,
        }))
    }
}

pub fn node(role: &str, name: &str, reference: &str) -> Node {
    Node {
        name: name.to_owned(),
        reference: reference.to_owned(),
        bounds: Some(Bounds {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        }),
        ..Node::new(role)
    }
}

pub fn page(children: Vec<Node>) -> Node {
    let rows = (20..28).map(|at| node("text", &format!("Row {at}"), &format!("e{at}")));
    Node {
        children: rows.chain(children).collect(),
        ..node("page", "Tickets", "e1")
    }
}

pub fn staged(pages: Vec<Node>) -> (Arc<Stage>, Desk) {
    let stage = Arc::new(Stage {
        pages: Mutex::new(pages.into()),
        ..Stage::default()
    });
    let desk = desk(Arc::new(Drawer(Arc::clone(&stage))), PHONE);
    desk.call("get_accessibility_tree", json!({}));
    stage.log.lock().unwrap().clear();
    (stage, desk)
}
