use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_devices::live::{Live, polled};
use ade_devices::{Device, DeviceError};

const NO_STREAM: &str =
    "This device has no live stream yet, so Usta takes one screenshot after another.";

pub(crate) struct Screen {
    pub id: String,
    pub platform: &'static str,
    pub label: String,
    pub live: Live,
    device: Arc<Mutex<Box<dyn Device>>>,
    open: AtomicBool,
}

impl Screen {
    pub(crate) fn start(id: &str, device: Box<dyn Device>) -> Arc<Self> {
        let (platform, label, given) = (device.platform(), device.label(), device.live());
        let device = Arc::new(Mutex::new(device));
        Arc::new(Self {
            id: id.to_owned(),
            platform,
            label,
            live: given.unwrap_or_else(|| polled(Arc::clone(&device), "", NO_STREAM)),
            device,
            open: AtomicBool::new(true),
        })
    }

    pub(crate) fn device(&self) -> MutexGuard<'_, Box<dyn Device>> {
        self.device.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }

    pub(crate) fn stop(&self) -> Result<(), DeviceError> {
        self.open.store(false, Ordering::SeqCst);
        self.live.close();
        self.device().stop()
    }
}
