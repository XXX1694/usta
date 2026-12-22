use std::sync::{Arc, MutexGuard};
use std::time::Duration;

use ade_board::{Doing, Seat};
use ade_bridge::Caller;
use ade_devices::live::Live;
use ade_devices::{Before, Device, DeviceError, Frame, Node, Setting, Target};

use super::ledger::Ledger;
use crate::toolbox::acts::{Deed, Draft};
use crate::toolbox::bench::Bench;
use crate::toolbox::screen::Screen;
use crate::toolbox::words::{self, Field};

pub const SCENARIO: &str = "scenario";
const PATIENCE: Duration = Duration::from_secs(20);
const HELD: &str = "the person is using this device";
const UNTYPED: &str = "the text could not be typed";

pub(super) struct LaneSeat {
    screen: Arc<Screen>,
    bench: Arc<Bench>,
    ledger: Arc<Ledger>,
    is_borrowed: bool,
}

pub fn runner() -> Caller {
    Caller {
        agent: Some(SCENARIO.to_owned()),
        kind: Some(SCENARIO.to_owned()),
    }
}

fn said(error: DeviceError) -> String {
    error.to_string()
}

impl LaneSeat {
    pub(super) fn owning(screen: Arc<Screen>, bench: Arc<Bench>, ledger: Arc<Ledger>) -> Self {
        Self {
            screen,
            bench,
            ledger,
            is_borrowed: false,
        }
    }

    pub(super) fn borrowing(screen: Arc<Screen>, bench: Arc<Bench>, ledger: Arc<Ledger>) -> Self {
        Self {
            screen,
            bench,
            ledger,
            is_borrowed: true,
        }
    }

    fn device(&self) -> MutexGuard<'_, Box<dyn Device>> {
        self.screen.device()
    }

    fn free(&self) -> Result<MutexGuard<'_, Box<dyn Device>>, String> {
        let hold = self.screen.live.hold();
        loop {
            if !hold.wait_until_free(PATIENCE) {
                return Err(HELD.to_owned());
            }
            let device = self.device();
            if !hold.is_held() {
                return Ok(device);
            }
        }
    }

    fn tell(&self, draft: Draft, run: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let begun = self.bench.acts.begin_by(runner(), draft);
        match run() {
            Ok(()) => {
                begun.landed(None);
                Ok(())
            }
            Err(why) => {
                begun.failed(why.clone());
                Err(why)
            }
        }
    }

    fn draft(&self, deed: Deed, words: String) -> Draft {
        Draft {
            screen: self.screen.id.clone(),
            deed,
            area: None,
            words,
        }
    }
}

impl Seat for LaneSeat {
    fn screen(&self) -> String {
        self.screen.id.clone()
    }

    fn live(&self) -> Option<Live> {
        Some(self.screen.live.clone())
    }

    fn look(&mut self) -> Result<Node, String> {
        let touches = self.screen.live.hold().touches();
        let tree = Arc::new(self.device().tree().map_err(said)?);
        self.screen.looked(Arc::clone(&tree), touches);
        Ok(tree.as_ref().clone())
    }

    fn act(&mut self, doing: &Doing<'_>) -> Result<(), String> {
        let mut device = self.free()?;
        let place = |device: &dyn Device, (x, y): (i32, i32)| {
            let area = device.place_of(&Target::Point { x, y });
            area.map(|area| area.center())
        };
        match doing {
            Doing::Open(app) => {
                let draft = self.draft(Deed::Open, words::open(app));
                self.tell(draft, || device.open(app).map_err(said))
            }
            Doing::Tap { target, node } => {
                let mut draft = self.draft(Deed::Tap, words::tap(*node));
                draft.area = device.place_of(target);
                self.tell(draft, || device.tap(target).map_err(said))
            }
            Doing::Type {
                text,
                shown,
                into,
                secret,
            } => {
                let field = if *secret { Field::Secret } else { Field::Open };
                let mut draft = self.draft(Deed::Type, words::typed(shown, &field));
                let reference = into.map(|node| node.reference.as_str());
                draft.area = reference
                    .and_then(|reference| device.place_of(&Target::Element(reference.to_owned())));
                let typed = |error: DeviceError| {
                    let why = said(error);
                    if *secret && why.contains(text) {
                        UNTYPED.to_owned()
                    } else {
                        why
                    }
                };
                self.tell(draft, || device.type_text(text, reference).map_err(typed))
            }
            Doing::Press(key) => {
                let draft = self.draft(Deed::Key, words::press(*key));
                self.tell(draft, || device.key(*key).map_err(said))
            }
            Doing::Swipe { from, to } => {
                let ends = place(device.as_ref(), *from).zip(place(device.as_ref(), *to));
                let words = words::swipe(*from, *to).to_owned();
                let draft = self.draft(Deed::Swipe { ends }, words);
                self.tell(draft, || device.swipe(*from, *to).map_err(said))
            }
        }
    }

    fn checked(&mut self, name: &str, passed: bool) {
        let draft = self.draft(Deed::Check { passed }, words::check(name));
        let _ = self.tell(draft, || Ok(()));
    }

    fn still(&mut self) -> Result<Frame, String> {
        self.device().screenshot().map_err(said)
    }

    fn set(&mut self, setting: &Setting, app: &str) -> Result<Before, String> {
        let mut device = self.free()?;
        let before = device.set(setting, app).map_err(said)?;
        self.ledger.owes(device.as_ref(), &before);
        Ok(before)
    }

    fn put_back(&mut self, before: &Before) -> Result<(), String> {
        let mut device = self.device();
        device.put_back(before).map_err(said)?;
        self.ledger.paid(device.as_ref(), before);
        Ok(())
    }

    fn quit_app(&mut self, app: &str) -> Result<(), String> {
        self.free()?.quit_app(app).map_err(said)
    }

    fn crashed(&mut self) -> bool {
        self.device().crashed()
    }

    fn leave(self: Box<Self>) -> Result<(), String> {
        if self.is_borrowed {
            return Ok(());
        }
        let mut work = self.bench.work();
        let left = self.bench.detach(&mut work, &self.screen.id);
        left.map(drop).map_err(said)
    }
}

impl Drop for LaneSeat {
    fn drop(&mut self) {
        if self.is_borrowed {
            self.screen.lend_to_a_run(false);
            return;
        }
        let mut work = self.bench.work();
        if let Err(error) = self.bench.detach(&mut work, &self.screen.id) {
            tracing::warn!(%error, "a device of a lane was not stopped");
        }
    }
}
