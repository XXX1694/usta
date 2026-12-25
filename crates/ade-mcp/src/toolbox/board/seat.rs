use std::sync::{Arc, MutexGuard};
use std::time::Duration;

use ade_board::{Doing, Seat};
use ade_bridge::Caller;
use ade_devices::live::{Area, Calm, Live};
use ade_devices::{Before, Device, DeviceError, Frame, Node, Setting, Target};

use super::ledger::Ledger;
use crate::toolbox::acts::{Begun, Deed, Draft};
use crate::toolbox::bench::Bench;
use crate::toolbox::looking::after_opening;
use crate::toolbox::screen::{Focus, Lease, Screen};
use crate::toolbox::words::{self, Field};

pub const SCENARIO: &str = "scenario";
const PATIENCE: Duration = Duration::from_secs(20);
const PATIENCE_OF_AN_AGENT: Duration = Duration::from_secs(4);
const HELD: &str = "the person is using this device";
const TOUCHED: &str = "the person used this device in the middle of the list";
const UNTYPED: &str = "the text could not be typed";

#[derive(Clone, Debug, PartialEq, Eq)]
enum Who {
    Scenario,
    Agent {
        tool_use: Option<String>,
        touches: u64,
    },
}

pub(super) struct LaneSeat {
    screen: Arc<Screen>,
    bench: Arc<Bench>,
    ledger: Arc<Ledger>,
    lease: Option<Lease>,
    who: Who,
    calm: Calm,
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
            lease: None,
            who: Who::Scenario,
            calm: Calm::default(),
        }
    }

    pub(super) fn borrowing(
        screen: Arc<Screen>,
        bench: Arc<Bench>,
        ledger: Arc<Ledger>,
        lease: Lease,
    ) -> Self {
        Self {
            screen,
            bench,
            ledger,
            lease: Some(lease),
            who: Who::Scenario,
            calm: Calm::default(),
        }
    }

    pub(super) fn for_a_list(
        screen: Arc<Screen>,
        bench: Arc<Bench>,
        ledger: Arc<Ledger>,
        lease: Lease,
        tool_use: Option<String>,
    ) -> Self {
        let touches = screen.live.hold().touches();
        let mut seat = Self::borrowing(screen, bench, ledger, lease);
        seat.who = Who::Agent { tool_use, touches };
        seat
    }

    fn device(&self) -> MutexGuard<'_, Box<dyn Device>> {
        self.screen.device()
    }

    fn free(&self) -> Result<MutexGuard<'_, Box<dyn Device>>, String> {
        let hold = self.screen.live.hold();
        let (patience, known) = match &self.who {
            Who::Scenario => (PATIENCE, None),
            Who::Agent { touches, .. } => (PATIENCE_OF_AN_AGENT, Some(*touches)),
        };
        loop {
            let was_touched = || known.is_some_and(|known| hold.touches() != known);
            if !was_touched() && !hold.wait_until_free(patience) && !was_touched() {
                return Err(HELD.to_owned());
            }
            if was_touched() {
                return Err(TOUCHED.to_owned());
            }
            let device = self.device();
            if !hold.is_held() {
                return Ok(device);
            }
        }
    }

    fn begin(&self, draft: Draft) -> Begun<'_> {
        let acts = &self.bench.acts;
        let begun = match &self.who {
            Who::Scenario => acts.begin_by(runner(), draft),
            Who::Agent { tool_use, .. } => acts.begin(tool_use.as_deref(), draft),
        };
        self.screen.eyes.open(&self.screen.live);
        begun
    }

    fn tell(
        &self,
        device: &mut dyn Device,
        (draft, at): (Draft, Option<&Target>),
        run: impl FnOnce(&mut dyn Device) -> Result<(), String>,
    ) -> Result<(), String> {
        let late = at.filter(|_| draft.area.is_none());
        let begun = self.begin(draft);
        match run(device) {
            Ok(()) => {
                begun.landed(late.and_then(|at| device.place_of(at)));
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

impl LaneSeat {
    fn does(&self, device: &mut dyn Device, doing: &Doing<'_>, field: Field) -> Result<(), String> {
        let place = |device: &dyn Device, (x, y): (i32, i32)| {
            let area = device.place_of(&Target::Point { x, y });
            area.map(|area| area.center())
        };
        match doing {
            Doing::Open(app) => {
                let draft = self.draft(Deed::Open, words::open(app));
                self.tell(device, (draft, None), |device| {
                    device.open(app).map_err(said)
                })
            }
            Doing::Tap { target, node } => {
                let mut draft = self.draft(Deed::Tap, words::tap(*node));
                draft.area = device.locate(target);
                self.tell(device, (draft, Some(target)), |device| {
                    device.tap(target).map_err(said)
                })
            }
            Doing::Type {
                text, shown, into, ..
            } => {
                let mut draft = self.draft(Deed::Type, words::typed(shown, &field));
                let reference = into.map(|node| node.reference.as_str());
                let field_at = reference.map(|known| Target::Element(known.to_owned()));
                draft.area = field_at.as_ref().and_then(|at| device.locate(at));
                let typed = |error: DeviceError| {
                    let why = said(error);
                    if field != Field::Open && why.contains(text) {
                        UNTYPED.to_owned()
                    } else {
                        why
                    }
                };
                self.tell(device, (draft, field_at.as_ref()), |device| {
                    device.type_text(text, reference).map_err(typed)
                })
            }
            Doing::Press(key) => {
                let draft = self.draft(Deed::Key, words::press(*key));
                self.tell(device, (draft, None), |device| {
                    device.key(*key).map_err(said)
                })
            }
            Doing::Swipe { from, to } => {
                let ends = place(device, *from).zip(place(device, *to));
                let words = words::swipe(*from, *to).to_owned();
                let draft = self.draft(Deed::Swipe { ends }, words);
                self.tell(device, (draft, None), |device| {
                    device.swipe(*from, *to).map_err(said)
                })
            }
        }
    }

    fn field(&self, into: Option<&Node>, text: &str, secret: bool) -> Field {
        if secret {
            return Field::Secret;
        }
        if self.who == Who::Scenario {
            return Field::Open;
        }
        let focused = self.screen.field(&self.screen.focus());
        words::field(into.or(focused.as_ref()), text.contains(['\t', '\n']))
    }

    fn is_done(&self, doing: &Doing<'_>, field: Field) {
        let on = |node: Option<&Node>| {
            let reference = node.map(|node| node.reference.clone());
            reference.map_or(Focus::Unknown, Focus::On)
        };
        let screen = &self.screen;
        match doing {
            Doing::Tap { node, .. } => screen.move_focus(on(*node)),
            Doing::Type { into, .. } if into.is_some() => screen.move_focus(on(*into)),
            Doing::Type { .. } => {}
            _ => screen.move_focus(Focus::Unknown),
        }
        if let Doing::Type { text, .. } = doing
            && field == Field::Secret
        {
            screen.keeps_secret(text);
        }
        if self.who == Who::Scenario {
            return;
        }
        let tape = &self.bench.tape;
        match doing {
            Doing::Open(app) => tape.opened(screen, app),
            Doing::Tap { target, node } => {
                let at = match target {
                    Target::Point { x, y } => (*x, *y),
                    Target::Element(_) => (0, 0),
                };
                tape.tapped(screen, node.map(|node| node.reference.as_str()), at);
            }
            Doing::Type { text, into, .. } => {
                let into = into.map(|node| node.reference.as_str());
                tape.typed(screen, text, into, field);
            }
            Doing::Press(key) => tape.pressed(screen, *key),
            Doing::Swipe { from, to } => tape.swiped(screen, *from, *to),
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
        self.calm = Calm::when_nothing_was_done();
        let touches = self.screen.live.hold().touches();
        let tree = Arc::new(self.device().tree().map_err(said)?);
        self.screen.looked(Arc::clone(&tree), touches);
        Ok(tree.as_ref().clone())
    }

    fn heads_for(&mut self, next: &Node) {
        let there = Target::Element(next.reference.clone());
        let Some(area) = self.device().locate(&there) else {
            return;
        };
        let acts = &self.bench.acts;
        let by = match &self.who {
            Who::Scenario => Some(runner()),
            Who::Agent { tool_use, .. } => acts.who_called(tool_use.as_deref()),
        };
        acts.heads(by, &self.screen.id, area);
    }

    fn settled(&mut self) -> Option<Result<Node, String>> {
        let settled = self.screen.settled(self.calm);
        let now = settled.ok().filter(|now| !now.was_blind)?;
        Some(Ok(now.tree.as_ref().clone()))
    }

    fn act(&mut self, doing: &Doing<'_>) -> Result<(), String> {
        self.calm = match doing {
            Doing::Open(_) => after_opening(self.screen.platform),
            Doing::Type { .. } => Calm::after_typing(),
            _ => Calm::default(),
        };
        let mut device = self.free()?;
        let field = match doing {
            Doing::Type {
                text, into, secret, ..
            } => self.field(*into, text, *secret),
            _ => Field::Open,
        };
        let done = self.does(device.as_mut(), doing, field);
        drop(device);
        if done.is_ok() {
            self.is_done(doing, field);
        }
        done
    }

    fn checked(&mut self, name: &str, passed: bool) {
        let draft = self.draft(Deed::Check { passed }, words::check(name));
        self.begin(draft).landed(None);
    }

    fn still(&mut self) -> Result<Frame, String> {
        self.device().screenshot().map_err(said)
    }

    fn private(&mut self) -> Result<Vec<Area>, String> {
        let sketch = self.device().sketch().map_err(said)?;
        let private = sketch.parts().iter().filter(|part| part.is_private);
        Ok(private.map(|part| part.area).collect())
    }

    fn mood(&mut self) -> String {
        self.device().mood()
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
        if self.lease.is_some() {
            return Ok(());
        }
        self.bench.let_go(&self.screen.id).map_err(said)
    }
}

impl Drop for LaneSeat {
    fn drop(&mut self) {
        if self.lease.is_some() {
            return;
        }
        if let Err(error) = self.bench.let_go(&self.screen.id) {
            tracing::warn!(%error, "a device of a lane was not stopped");
        }
    }
}
