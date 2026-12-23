#![allow(dead_code)]

pub mod desk;
pub mod harbor;
pub mod phones;
pub mod stand_in;

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use ade_core::{BusEvent, BusRecv, BusSubscription, EventBus, SessionId, TracePayload};
use ade_devices::{Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{Listed, Machine, Reply, Toolbox};
use serde_json::Value;
use tempfile::TempDir;

pub const PNG: [u8; 6] = [0x89, b'P', b'N', b'G', 1, 2];

pub fn picture(shade: u8) -> Frame {
    let pixels = image::RgbImage::from_pixel(8, 4, image::Rgb([shade; 3]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    Frame::png(bytes.into_inner())
}

pub fn without_a_look(mut arguments: Value) -> Value {
    if arguments.get("look").is_none() && arguments.is_object() {
        arguments["look"] = Value::Bool(false);
    }
    arguments
}

#[derive(Clone, Default)]
pub struct Notes {
    pub calls: Arc<Mutex<Vec<String>>>,
    pub crashed: Arc<AtomicBool>,
    pub frames: Arc<AtomicU8>,
    pub shot: Arc<Mutex<Option<Vec<u8>>>>,
}

impl Notes {
    pub fn note(&self, call: impl Into<String>) {
        self.calls.lock().unwrap().push(call.into());
    }

    pub fn taken(&self) -> Vec<String> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }
}

struct FakeDevice {
    notes: Notes,
    opened: String,
}

impl Device for FakeDevice {
    fn platform(&self) -> &'static str {
        "web"
    }

    fn label(&self) -> String {
        self.opened.clone()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        self.notes.note(format!("open {target}"));
        self.opened = target.to_owned();
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        self.notes.note("tree");
        let mut page = Node::new("page");
        page.name = "Cart".to_owned();
        let mut pay = Node::new("button");
        pay.name = "Pay".to_owned();
        pay.reference = "e7".to_owned();
        page.children.push(pay);
        Ok(page)
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        match target {
            Target::Element(reference) if reference == "e404" => {
                Err(DeviceError::NoSuchElement(reference.clone()))
            }
            Target::Element(reference) => {
                self.notes.note(format!("tap {reference}"));
                Ok(())
            }
            Target::Point { x, y } => {
                self.notes.note(format!("tap {x},{y}"));
                Ok(())
            }
        }
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.notes
            .note(format!("type {text} into {}", into.unwrap_or("focus")));
        Ok(())
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.notes.note(format!("key {}", key.name()));
        Ok(())
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.notes.note(format!("swipe {from:?} {to:?}"));
        Ok(())
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        self.notes.note("screenshot");
        let shot = self.notes.shot.lock().unwrap().clone();
        Ok(Frame::png(shot.unwrap_or_else(|| PNG.to_vec())))
    }

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        let number = self.notes.frames.fetch_add(1, Ordering::SeqCst);
        Ok(Some(picture(number)))
    }

    fn rest(&mut self) {
        self.notes.note("rest");
    }

    fn problems(&mut self) -> Vec<String> {
        vec!["console error: boom".to_owned()]
    }

    fn crashed(&mut self) -> bool {
        self.notes.crashed.load(Ordering::SeqCst)
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        self.notes.note("stop");
        Ok(())
    }
}

pub struct FakeMachine {
    pub notes: Notes,
}

impl Machine for FakeMachine {
    fn list(&self) -> Vec<Listed> {
        vec![
            Listed::ready("web", "a headless browser page"),
            Listed::missing(
                "ios",
                "axe is not installed. Install it with: brew install cameroncooke/axe/axe",
            ),
        ]
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        if device != "web" {
            return Err(DeviceError::missing(
                "axe",
                "brew install cameroncooke/axe/axe",
            ));
        }
        self.notes.note("start web");
        Ok(Box::new(FakeDevice {
            notes: self.notes.clone(),
            opened: String::new(),
        }))
    }
}

pub struct Desk {
    pub home: TempDir,
    pub bus: EventBus,
    pub heard: BusSubscription,
    pub toolbox: Toolbox,
    pub notes: Notes,
    pub session: SessionId,
}

impl Desk {
    pub async fn call(&self, tool: &str, arguments: Value) -> Reply {
        let arguments = without_a_look(arguments);
        self.toolbox.call(self.session, tool, arguments).await
    }

    pub fn steps(&mut self) -> Vec<(String, String, Option<String>)> {
        let mut steps = Vec::new();
        while let Some(BusRecv::Event(BusEvent::Trace(event))) = self.heard.try_recv() {
            if let TracePayload::Device {
                action,
                detail,
                capture,
                ..
            } = &event.payload
            {
                assert_eq!(event.session_id, self.session);
                steps.push((action.clone(), detail.clone(), capture.clone()));
            } else {
                steps.push(("said".to_owned(), event.summary.clone(), None));
            }
        }
        steps
    }
}

pub fn desk() -> Desk {
    let home = TempDir::new().unwrap();
    let bus = EventBus::new(256);
    let heard = bus.subscribe();
    let notes = Notes::default();
    let machine = Arc::new(FakeMachine {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    Desk {
        home,
        bus,
        heard,
        toolbox,
        notes,
        session: SessionId::new(),
    }
}
