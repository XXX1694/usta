use std::sync::{Arc, MutexGuard, PoisonError};

use ade_devices::live::{Area, Live};
use ade_devices::{Before, Device, DeviceError, Frame, Key, Node, Setting, Sketch, Target};

use super::acting::HELD;
use super::registry::{Book, Common};

const OTHERS: &str = "Another session used this device after you last read the screen. Read it \
                      again with get_accessibility_tree before you go on.";
const LEFT: &str = "The device was stopped. Start it again with device_start.";

pub(super) struct Handle {
    common: Arc<Common>,
    book: Arc<Book>,
    user: u64,
    live: Live,
    has_left: bool,
}

type Held<'a> = MutexGuard<'a, Box<dyn Device>>;

fn refused(why: &str) -> DeviceError {
    DeviceError::Refused(why.to_owned())
}

impl Handle {
    pub(super) fn of(common: Arc<Common>, book: Arc<Book>, user: u64) -> Self {
        Self {
            live: common.live.guest(),
            common,
            book,
            user,
            has_left: false,
        }
    }

    fn device(&self) -> Held<'_> {
        let device = &self.common.device;
        device.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn looking(&self) -> Result<Held<'_>, DeviceError> {
        if self.has_left {
            return Err(refused(LEFT));
        }
        Ok(self.device())
    }

    fn free(&self) -> Result<Held<'_>, DeviceError> {
        let device = self.looking()?;
        if self.live.hold().is_held() {
            return Err(refused(HELD));
        }
        Ok(device)
    }

    fn moving(&self, by_reference: bool) -> Result<Held<'_>, DeviceError> {
        let device = self.free()?;
        if self.common.is_behind(self.user, by_reference) {
            return Err(refused(OTHERS));
        }
        self.common.moves(self.user);
        Ok(device)
    }
}

fn is_reference(target: &Target) -> bool {
    matches!(target, Target::Element(_))
}

impl Device for Handle {
    fn platform(&self) -> &'static str {
        self.common.named.0
    }

    fn label(&self) -> String {
        self.common.named.1.clone()
    }

    fn lasting_name(&self) -> Option<String> {
        self.looking().ok()?.lasting_name()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        let mut device = self.free()?;
        self.common.begins_anew(self.user);
        device.open(target)
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        let mut device = self.looking()?;
        let tree = device.tree()?;
        self.common.looks(self.user);
        Ok(tree)
    }

    fn sketch(&mut self) -> Result<Sketch, DeviceError> {
        self.looking()?.sketch()
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.moving(is_reference(target))?.tap(target)
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.moving(into.is_some())?.type_text(text, into)
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.moving(false)?.key(key)
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.moving(false)?.swipe(from, to)
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        self.looking()?.screenshot()
    }

    fn still(&mut self) -> Result<Frame, DeviceError> {
        self.looking()?.still()
    }

    fn is_only_shown(&self) -> bool {
        self.device().is_only_shown()
    }

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        self.looking()?.frame()
    }

    fn live(&self) -> Option<Live> {
        Some(self.live.clone())
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        let device = self.looking().ok()?;
        let is_behind = self.common.is_behind(self.user, is_reference(target));
        (!is_behind).then(|| device.place_of(target)).flatten()
    }

    fn locate(&mut self, target: &Target) -> Option<Area> {
        let mut device = self.looking().ok()?;
        let is_behind = self.common.is_behind(self.user, is_reference(target));
        (!is_behind).then(|| device.locate(target)).flatten()
    }

    fn is_loading(&mut self) -> bool {
        self.looking().is_ok_and(|mut device| device.is_loading())
    }

    fn mood(&mut self) -> String {
        self.looking()
            .map_or_else(|_| String::new(), |mut device| device.mood())
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        self.looking()?.touch_size()
    }

    fn set(&mut self, setting: &Setting, app: &str) -> Result<Before, DeviceError> {
        self.moving(false)?.set(setting, app)
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        self.looking()?.put_back(before)
    }

    fn quit_app(&mut self, app: &str) -> Result<(), DeviceError> {
        self.moving(false)?.quit_app(app)
    }

    fn problems(&mut self) -> Vec<String> {
        self.looking()
            .map_or_else(|_| Vec::new(), |mut device| device.problems())
    }

    fn crashed(&mut self) -> bool {
        self.looking().is_ok_and(|mut device| device.crashed())
    }

    fn lent(&self) -> bool {
        self.common.lent()
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        if std::mem::replace(&mut self.has_left, true) {
            return Ok(());
        }
        self.live.close();
        self.book.leaves(&self.common, self.user)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            tracing::warn!(%error, "a device was not stopped by the last session that used it");
        }
    }
}
