use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ade_devices::{Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{Listed, Machine};

#[derive(Clone, Default)]
pub struct Notes {
    calls: Arc<Mutex<Vec<String>>>,
    frames: Arc<AtomicUsize>,
    phone: Arc<AtomicBool>,
    deaf: Arc<AtomicBool>,
}

impl Notes {
    fn note(&self, call: &str) {
        self.calls.lock().unwrap().push(call.to_owned());
    }

    pub fn show_a_phone_screen(&self) {
        self.phone.store(true, Ordering::SeqCst);
    }

    pub fn stop_taking_taps(&self) {
        self.deaf.store(true, Ordering::SeqCst);
    }

    fn shot(&self) -> Vec<u8> {
        if self.phone.load(Ordering::SeqCst) {
            sized(90, 400)
        } else {
            picture()
        }
    }

    pub fn starting(&self, prefix: &str) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|call| call.starts_with(prefix))
            .cloned()
            .collect()
    }

    pub fn has(&self, call: &str) -> bool {
        self.calls.lock().unwrap().iter().any(|known| known == call)
    }

    pub fn frames(&self) -> usize {
        self.frames.load(Ordering::SeqCst)
    }
}

pub fn picture() -> Vec<u8> {
    sized(16, 10)
}

fn sized(width: u32, height: u32) -> Vec<u8> {
    let pixels = image::RgbaImage::from_pixel(width, height, image::Rgba([24, 96, 200, 255]));
    let mut encoded = Cursor::new(Vec::new());
    pixels
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
    encoded.into_inner()
}

struct Page {
    notes: Notes,
    platform: &'static str,
    label: String,
}

impl Device for Page {
    fn platform(&self) -> &'static str {
        self.platform
    }

    fn label(&self) -> String {
        self.label.clone()
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        self.notes.note("open");
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        Ok(Node::new("page"))
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        if let Target::Point { x, y } = target {
            self.notes.note(&format!("tap {} {x},{y}", self.platform));
        }
        if self.notes.deaf.load(Ordering::SeqCst) {
            return Err(DeviceError::Failed {
                program: "adb".to_owned(),
                detail: "the device is offline".to_owned(),
            });
        }
        Ok(())
    }

    fn type_text(&mut self, _: &str, _: Option<&str>) -> Result<(), DeviceError> {
        Ok(())
    }

    fn key(&mut self, _: Key) -> Result<(), DeviceError> {
        Ok(())
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.notes.note(&format!(
            "swipe {} {},{} to {},{}",
            self.platform, from.0, from.1, to.0, to.1
        ));
        Ok(())
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        Ok((900, 4000))
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        Ok(Frame::png(picture()))
    }

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        self.notes.frames.fetch_add(1, Ordering::SeqCst);
        Ok(Some(Frame::png(self.notes.shot())))
    }

    fn rest(&mut self) {
        self.notes.note("rest");
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        self.notes.note("stop");
        Ok(())
    }
}

pub struct OnePage {
    pub notes: Notes,
}

impl Machine for OnePage {
    fn list(&self) -> Vec<Listed> {
        vec![Listed::ready("web", "a page")]
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.notes.note("start");
        Ok(Box::new(Page {
            notes: self.notes.clone(),
            platform: "web",
            label: "a page".to_owned(),
        }))
    }
}

pub struct TwoPhones {
    pub notes: Notes,
}

impl Machine for TwoPhones {
    fn list(&self) -> Vec<Listed> {
        vec![
            Listed::ready("ios:sim-1", "a simulator"),
            Listed::ready("android:emu-1", "an emulator"),
        ]
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.notes.note(&format!("start {device}"));
        let (platform, label) = match device.split_once(':') {
            Some(("ios", label)) => ("ios", label),
            Some(("android", label)) => ("android", label),
            _ => return Err(DeviceError::Refused(format!("no device {device}"))),
        };
        Ok(Box::new(Page {
            notes: self.notes.clone(),
            platform,
            label: label.to_owned(),
        }))
    }
}
