use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use ade_devices::{Device, DeviceError, Frame, Target};
use tokio::sync::watch;

use super::machine::WEB;

const WEB_PACE: Duration = Duration::from_millis(50);
const DEVICE_PACE: Duration = Duration::from_millis(150);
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

    pub(crate) fn touch(&self, at: (f32, f32)) -> Result<(), DeviceError> {
        let mut device = self.device();
        let size = device.touch_size()?;
        let (x, y) = placed(at, size);
        device.tap(&Target::Point { x, y })?;
        self.refresh(&mut device);
        Ok(())
    }

    pub(crate) fn drag(&self, from: (f32, f32), to: (f32, f32)) -> Result<(), DeviceError> {
        let mut device = self.device();
        let size = device.touch_size()?;
        device.swipe(placed(from, size), placed(to, size))?;
        self.refresh(&mut device);
        Ok(())
    }

    fn refresh(&self, device: &mut MutexGuard<'_, Box<dyn Device>>) {
        if let Ok(Some(frame)) = device.frame()
            && self.is_open()
        {
            self.frames.send_replace(Some(Arc::new(frame)));
        }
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

fn placed(at: (f32, f32), size: (i32, i32)) -> (i32, i32) {
    let across = (at.0.clamp(0.0, 1.0) * size.0 as f32).round() as i32;
    let down = (at.1.clamp(0.0, 1.0) * size.1 as f32).round() as i32;
    (across.min(size.0 - 1).max(0), down.min(size.1 - 1).max(0))
}

#[cfg(test)]
mod tests {
    use super::placed;

    #[test]
    fn a_share_of_the_picture_lands_on_the_device_point() {
        assert_eq!(placed((0.5, 0.5), (402, 874)), (201, 437));
        assert_eq!(placed((1.0, 1.0), (1280, 2856)), (1279, 2855));
        assert_eq!(placed((-0.2, 2.0), (100, 100)), (0, 99));
    }
}
