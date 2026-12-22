use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_devices::live::{Live, polled};
use ade_devices::{Device, DeviceError, Node};

const NO_STREAM: &str =
    "This device has no live stream yet, so Usta takes one screenshot after another.";

#[derive(Default)]
struct Look {
    tree: Option<Arc<Node>>,
    touches: u64,
    pressed: Option<String>,
}

pub(crate) struct Screen {
    pub id: String,
    pub platform: &'static str,
    pub label: String,
    pub live: Live,
    device: Arc<Mutex<Box<dyn Device>>>,
    look: Mutex<Look>,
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
            look: Mutex::default(),
            open: AtomicBool::new(true),
        })
    }

    pub(crate) fn device(&self) -> MutexGuard<'_, Box<dyn Device>> {
        self.device.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn looked(&self, tree: Arc<Node>, touches: u64) {
        *self.look() = Look {
            tree: Some(tree),
            touches,
            pressed: None,
        };
    }

    pub(crate) fn was_touched_since_the_look(&self) -> bool {
        self.live.hold().touches() != self.look().touches
    }

    pub(crate) fn element(&self, reference: &str) -> Option<Node> {
        let tree = self.look().tree.clone()?;
        let found = tree.find(reference).filter(|_| !reference.is_empty())?;
        Some(Node {
            children: Vec::new(),
            ..found.clone()
        })
    }

    pub(crate) fn pressed(&self, reference: Option<&str>) {
        self.look().pressed = reference.map(str::to_owned);
    }

    pub(crate) fn field(&self) -> Option<Node> {
        let (pressed, tree) = {
            let look = self.look();
            (look.pressed.clone(), look.tree.clone())
        };
        if let Some(pressed) = pressed {
            return self.element(&pressed);
        }
        tree?.focused_field().cloned()
    }

    fn look(&self) -> MutexGuard<'_, Look> {
        self.look.lock().unwrap_or_else(PoisonError::into_inner)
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
