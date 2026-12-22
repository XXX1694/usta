use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_devices::live::{Live, polled};
use ade_devices::{Device, DeviceError, Node};

pub(super) const NO_STREAM: &str =
    "This device has no live stream yet, so Usta takes one screenshot after another.";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Focus {
    #[default]
    Unknown,
    AsSeen,
    On(String),
}

#[derive(Default)]
struct Look {
    tree: Option<Arc<Node>>,
    touches: u64,
    focus: Focus,
}

pub(crate) struct Screen {
    pub id: String,
    pub platform: &'static str,
    pub label: String,
    pub live: Live,
    device: Arc<Mutex<Box<dyn Device>>>,
    look: Mutex<Look>,
    lent: AtomicBool,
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
            lent: AtomicBool::new(false),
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
            focus: Focus::AsSeen,
        };
    }

    pub(crate) fn tree(&self) -> Option<Arc<Node>> {
        self.look().tree.clone()
    }

    pub(crate) fn lend_to_a_run(&self, lent: bool) {
        self.lent.store(lent, Ordering::SeqCst);
    }

    pub(crate) fn is_lent_to_a_run(&self) -> bool {
        self.lent.load(Ordering::SeqCst)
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

    pub(crate) fn focus(&self) -> Focus {
        self.look().focus.clone()
    }

    pub(crate) fn move_focus(&self, focus: Focus) {
        self.look().focus = focus;
    }

    pub(crate) fn field(&self, focus: &Focus) -> Option<Node> {
        match focus {
            Focus::Unknown => None,
            Focus::On(reference) => self.element(reference),
            Focus::AsSeen => {
                let tree = self.look().tree.clone()?;
                tree.focused_field().cloned()
            }
        }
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
