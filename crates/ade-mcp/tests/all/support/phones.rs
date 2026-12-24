use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use ade_devices::{Device, DeviceError, Frame, Key, Node, Target};
use ade_mcp::{Listed, Machine};

use super::{PNG, picture};

pub const BOOTED_BY_USTA: &str = "android:Pixel_Test_API35";
pub const SAME_BY_SERIAL: &str = "android:emulator-5554";
pub const ANOTHER: &str = "android:emulator-5556";
pub const SLOW_TO_BOOT: &str = "android:Slow_Test_API35";

#[derive(Clone, Default)]
pub struct Log {
    lines: Arc<Mutex<Vec<String>>>,
    pub abandoned: Arc<AtomicBool>,
    pub camera_broken: Arc<AtomicBool>,
    pub frames: Arc<AtomicU8>,
}

impl Log {
    fn note(&self, line: impl Into<String>) {
        self.lines.lock().unwrap().push(line.into());
    }

    pub fn taken(&self) -> Vec<String> {
        std::mem::take(&mut *self.lines.lock().unwrap())
    }
}

struct Phone {
    log: Log,
    serial: &'static str,
    lent: bool,
}

impl Device for Phone {
    fn platform(&self) -> &'static str {
        "android"
    }

    fn label(&self) -> String {
        self.serial.to_owned()
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        Ok(Node::new("screen"))
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        let line = match target {
            Target::Point { x, y } => format!("tap {} {x},{y}", self.serial),
            Target::Element(_) => format!("tap {}", self.serial),
        };
        self.log.note(line);
        Ok(())
    }

    fn type_text(&mut self, _: &str, _: Option<&str>) -> Result<(), DeviceError> {
        Ok(())
    }

    fn key(&mut self, _: Key) -> Result<(), DeviceError> {
        Ok(())
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.log.note(format!(
            "swipe {} {},{} to {},{}",
            self.serial, from.0, from.1, to.0, to.1
        ));
        Ok(())
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        Ok((1000, 2000))
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        if self.log.camera_broken.load(Ordering::SeqCst) {
            return Err(DeviceError::TimedOut("the screenshot".to_owned()));
        }
        Ok(Frame::png(PNG.to_vec()))
    }

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        let shade = self.log.frames.fetch_add(1, Ordering::SeqCst);
        Ok(Some(picture(shade)))
    }

    fn lent(&self) -> bool {
        self.lent
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        let owner = if self.lent { "shut down" } else { "let go of" };
        self.log.note(format!("{owner} {}", self.serial));
        Ok(())
    }
}

pub struct Phones {
    pub log: Log,
    booting: Sender<()>,
    booted: Mutex<Receiver<()>>,
}

impl Phones {
    pub fn new() -> (Arc<Phones>, Sender<()>, Receiver<()>) {
        let (booting, has_begun) = channel();
        let (finish, booted) = channel();
        let phones = Arc::new(Phones {
            log: Log::default(),
            booting,
            booted: Mutex::new(booted),
        });
        (phones, finish, has_begun)
    }

    fn phone(&self, serial: &'static str, lent: bool) -> Box<dyn Device> {
        Box::new(Phone {
            log: self.log.clone(),
            serial,
            lent,
        })
    }
}

impl Machine for Phones {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.log.note(format!("start {device}"));
        match device {
            BOOTED_BY_USTA => Ok(self.phone("emulator-5554", true)),
            SAME_BY_SERIAL => Ok(self.phone("emulator-5554", false)),
            ANOTHER => Ok(self.phone("emulator-5556", false)),
            SLOW_TO_BOOT => {
                let _ = self.booting.send(());
                let _ = self.booted.lock().unwrap().recv();
                Ok(self.phone("emulator-5558", true))
            }
            other => Err(DeviceError::Refused(format!("there is no device {other}"))),
        }
    }

    fn abandon(&self) {
        self.log.abandoned.store(true, Ordering::SeqCst);
        self.log.note("abandon");
    }
}
