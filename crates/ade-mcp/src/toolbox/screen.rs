use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;

use ade_devices::live::{Calm, Live, polled};
use ade_devices::{Device, DeviceError, Node};

use super::eyes::Eyes;
use super::machine::WEB;

pub(super) const NO_STREAM: &str = "No live stream from this device, screenshots instead";

const SHORTEST_SECRET: usize = 3;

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
    owes: Option<(Calm, Instant)>,
    focus: Focus,
    secrets: Vec<String>,
    opened: Option<String>,
}

pub(crate) struct Screen {
    pub id: String,
    pub platform: &'static str,
    pub label: String,
    pub is_only_shown: bool,
    name: OnceLock<String>,
    pub live: Live,
    pub eyes: Eyes,
    device: Arc<Mutex<Box<dyn Device>>>,
    look: Mutex<Look>,
    lent: Mutex<Option<&'static str>>,
    open: AtomicBool,
}

pub(crate) struct Lease {
    screen: Arc<Screen>,
}

impl Drop for Lease {
    fn drop(&mut self) {
        *self.screen.lent() = None;
    }
}

impl Screen {
    pub(crate) fn start(id: &str, device: Box<dyn Device>) -> Arc<Self> {
        let (platform, label, given) = (device.platform(), device.label(), device.live());
        let is_only_shown = device.is_only_shown();
        let device = Arc::new(Mutex::new(device));
        Arc::new(Self {
            id: id.to_owned(),
            platform,
            label,
            is_only_shown,
            name: OnceLock::new(),
            live: given.unwrap_or_else(|| polled(Arc::clone(&device), "", NO_STREAM)),
            device,
            eyes: Eyes::default(),
            look: Mutex::default(),
            lent: Mutex::default(),
            open: AtomicBool::new(true),
        })
    }

    pub(crate) fn call_it(&self, name: String) {
        let _ = self.name.set(name);
    }

    pub(super) fn given_name(&self) -> Option<&str> {
        self.name.get().map(String::as_str)
    }

    pub(super) fn has_opened(&self, app: Option<String>) {
        self.look().opened = app;
    }

    pub(super) fn opened(&self) -> Option<String> {
        self.look().opened.clone()
    }

    pub(crate) fn is_named_like(&self, other: &Screen) -> bool {
        self.platform == other.platform && self.label == other.label
    }

    pub(crate) fn is_the_same(&self, wanted: &dyn Device) -> bool {
        self.platform != WEB
            && self.platform == wanted.platform()
            && self.label == wanted.label()
            && (self.device().lent() || !wanted.lent())
    }

    pub(crate) fn device(&self) -> MutexGuard<'_, Box<dyn Device>> {
        self.device.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn looked(&self, tree: Arc<Node>, touches: u64) {
        let mut look = self.look();
        look.tree = Some(tree);
        look.touches = touches;
        look.owes = None;
        look.focus = Focus::AsSeen;
    }

    pub(crate) fn looked_after_an_act(&self, tree: Arc<Node>, touches: u64) {
        let kept = match self.focus() {
            Focus::On(field) if tree.focused_field().is_none() && tree.find(&field).is_some() => {
                Focus::On(field)
            }
            _ => Focus::AsSeen,
        };
        self.looked(tree, touches);
        self.move_focus(kept);
    }

    pub(crate) fn keeps_secret(&self, text: &str) {
        let is_worth_it = text.chars().count() >= SHORTEST_SECRET;
        let mut look = self.look();
        if is_worth_it && !look.secrets.iter().any(|known| known == text) {
            look.secrets.push(text.to_owned());
        }
    }

    pub(crate) fn secrets(&self) -> Vec<String> {
        self.look().secrets.clone()
    }

    pub(crate) fn tree(&self) -> Option<Arc<Node>> {
        self.look().tree.clone()
    }

    fn lent(&self) -> MutexGuard<'_, Option<&'static str>> {
        self.lent.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn lend_to_a_run(self: &Arc<Self>, why: &'static str) -> Result<Lease, String> {
        let mut lent = self.lent();
        if let Some(taken) = *lent {
            return Err(taken.to_owned());
        }
        *lent = Some(why);
        Ok(Lease {
            screen: Arc::clone(self),
        })
    }

    pub(crate) fn lent_to_a_run(&self) -> Option<&'static str> {
        *self.lent()
    }

    pub(crate) fn acted_unseen(&self, calm: Calm) {
        self.look().owes = Some((calm, Instant::now()));
    }

    pub(crate) fn owed_calm(&self) -> Option<Calm> {
        let (calm, since) = self.look().owes?;
        Some(calm.what_is_left_after(since.elapsed()))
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
        self.eyes.close();
        self.live.close();
        self.device().stop()
    }
}

#[cfg(test)]
mod tests {
    use ade_devices::DemoPhone;

    use super::*;

    #[test]
    fn a_screen_is_lent_once_and_only_its_borrower_gives_it_back() -> Result<(), String> {
        let screen = Screen::start("ios:one", Box::new(DemoPhone::default()));
        let list = screen.lend_to_a_run("a list")?;
        assert_eq!(
            screen.lend_to_a_run("a run").err().as_deref(),
            Some("a list")
        );
        assert_eq!(screen.lent_to_a_run(), Some("a list"));
        drop(list);
        assert_eq!(screen.lent_to_a_run(), None);
        screen.lend_to_a_run("a run").map(drop)
    }
}
