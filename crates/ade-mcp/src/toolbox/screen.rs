use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use ade_devices::{Device, DeviceError, Frame};
use tokio::sync::watch;

use super::machine::WEB;

const WEB_PACE: Duration = Duration::from_millis(50);
const DEVICE_PACE: Duration = Duration::from_millis(700);
const IDLE_PACE: Duration = Duration::from_millis(150);

pub(crate) struct Screen {
    pub id: String,
    pub platform: &'static str,
    pub label: String,
    device: Mutex<Box<dyn Device>>,
    frames: watch::Sender<Option<Arc<Frame>>>,
    watched: AtomicBool,
    open: AtomicBool,
}

impl Screen {
    pub(crate) fn start(id: &str, device: Box<dyn Device>) -> Arc<Self> {
        let screen = Arc::new(Self {
            id: id.to_owned(),
            platform: device.platform(),
            label: device.label(),
            device: Mutex::new(device),
            frames: watch::channel(None).0,
            watched: AtomicBool::new(false),
            open: AtomicBool::new(true),
        });
        let streamed = Arc::clone(&screen);
        thread::spawn(move || streamed.stream());
        screen
    }

    pub(crate) fn device(&self) -> MutexGuard<'_, Box<dyn Device>> {
        self.device.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn frames(&self) -> watch::Receiver<Option<Arc<Frame>>> {
        self.frames.subscribe()
    }

    pub(crate) fn watch(&self, watched: bool) {
        self.watched.store(watched, Ordering::Relaxed);
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }

    pub(crate) fn stop(&self) -> Result<(), DeviceError> {
        self.open.store(false, Ordering::SeqCst);
        self.frames.send_replace(None);
        self.device().stop()
    }

    fn stream(&self) {
        let pace = if self.platform == WEB {
            WEB_PACE
        } else {
            DEVICE_PACE
        };
        let mut resting = true;
        while self.is_open() {
            if !self.watched.load(Ordering::Relaxed) {
                if !resting {
                    self.device().rest();
                    resting = true;
                }
                thread::sleep(IDLE_PACE);
                continue;
            }
            resting = false;
            let frame = {
                let mut device = self.device();
                if !self.is_open() {
                    break;
                }
                device.frame()
            };
            if let Ok(Some(frame)) = frame
                && self.is_open()
            {
                self.frames.send_replace(Some(Arc::new(frame)));
            }
            thread::sleep(pace);
        }
    }
}
