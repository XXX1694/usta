use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ade_board::{Aim, Claim, Draft, Privacy, Recorder, Step};
use ade_devices::Key;
use serde_json::Value;

use super::lender::platform_of;
use super::steps::is_kept_by_the_seat;
use crate::toolbox::bench::Bench;
use crate::toolbox::handle::word;
use crate::toolbox::screen::Screen;
use crate::toolbox::words::Field;

const STATES: [&str; 4] = ["there", "enabled", "disabled", "value"];

#[derive(Default)]
struct Reel {
    recorders: HashMap<String, Recorder>,
    last: Option<Draft>,
}

#[derive(Default)]
pub(crate) struct Tape {
    reel: Mutex<Reel>,
}

impl Tape {
    fn reel(&self) -> MutexGuard<'_, Reel> {
        self.reel.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn on(&self, screen: &Screen, record: impl FnOnce(&mut Recorder)) {
        let Ok(platform) = platform_of(&screen.id) else {
            return;
        };
        let mut reel = self.reel();
        let recorder = reel
            .recorders
            .entry(screen.id.clone())
            .or_insert_with(|| Recorder::on(platform, model_of(screen)));
        record(recorder);
    }

    pub(crate) fn opened(&self, screen: &Screen, target: &str) {
        self.on(screen, |recorder| recorder.opened(target));
    }

    pub(crate) fn tapped(&self, screen: &Screen, reference: Option<&str>, at: (i32, i32)) {
        let Some(tree) = screen.tree() else { return };
        self.on(screen, |recorder| {
            let device = recorder.device().to_owned();
            let node = reference.and_then(|reference| tree.find(reference));
            let aim = match (node, reference) {
                (Some(node), _) => Aim::of(node, &tree, &device),
                (None, Some(_)) => return,
                (None, None) => Aim::at_point(at, &tree, &device),
            };
            if !aim.is_empty() {
                recorder.tapped(aim);
            }
        });
    }

    pub(crate) fn typed(&self, screen: &Screen, text: &str, into: Option<&str>, field: Field) {
        let tree = screen.tree();
        self.on(screen, |recorder| {
            let device = recorder.device().to_owned();
            let node = into
                .zip(tree.as_ref())
                .and_then(|(reference, tree)| tree.find(reference));
            let aim = node
                .zip(tree.as_ref())
                .map(|(node, tree)| Aim::of(node, tree, &device));
            let how = match field {
                Field::Open => Privacy::Open,
                Field::Secret => Privacy::Secret,
                Field::Unknown => Privacy::Unknown,
            };
            recorder.typed(text, aim.filter(|aim| !aim.is_empty()), node, how);
        });
    }

    pub(crate) fn pressed(&self, screen: &Screen, key: Key) {
        self.on(screen, |recorder| recorder.pressed(key));
    }

    pub(crate) fn swiped(&self, screen: &Screen, from: (i32, i32), to: (i32, i32)) {
        let size = screen.tree().and_then(|tree| tree.extent());
        self.on(screen, |recorder| recorder.swiped(from, to, size));
    }

    pub(crate) fn begun(&self, bench: &Bench, name: &str) {
        if let Some(screen) = bench.work().active() {
            self.on(screen, |recorder| recorder.begun(name));
        }
    }

    pub(crate) fn checked(&self, screen: &Screen, name: &str, passed: bool, claim: Claim) {
        let tree = screen.tree();
        self.on(screen, |recorder| {
            recorder.checked(name, passed, claim, tree.as_deref());
        });
    }

    pub(crate) fn finished(&self, bench: &Bench) {
        let Some(active) = bench.work().active().map(|screen| screen.id.clone()) else {
            return;
        };
        let mut reel = self.reel();
        let draft = reel.recorders.get_mut(&active).map(Recorder::finished);
        reel.last = draft.or(reel.last.take());
    }

    pub(super) fn played(&self, screen: &Screen, step: &Step) {
        if !is_kept_by_the_seat(&step.act) {
            self.on(screen, |recorder| recorder.plays(step));
        }
    }

    pub(super) fn can_be_kept(&self, screen: &Screen) {
        let mut reel = self.reel();
        let draft = reel.recorders.get(&screen.id).and_then(Recorder::so_far);
        reel.last = draft.or(reel.last.take());
    }

    pub(super) fn last(&self) -> Option<Draft> {
        self.reel().last.clone()
    }
}

pub(super) fn model_of(screen: &Screen) -> &str {
    match screen.live.model() {
        "" => &screen.label,
        model => model,
    }
}

pub(crate) fn claim_in(
    arguments: &Value,
    screen: Option<&Screen>,
    words: &str,
) -> Result<Claim, String> {
    if let Some(gone) = word(arguments, "gone") {
        return Ok(Claim::Gone(gone.to_owned()));
    }
    let Some(reference) = word(arguments, "ref") else {
        return Ok(Claim::Words(words.to_owned()));
    };
    let unknown = || format!("There is no element {reference} on the last read screen.");
    let screen = screen.ok_or_else(unknown)?;
    let tree = screen.tree().ok_or_else(unknown)?;
    let node = tree.find(reference).ok_or_else(unknown)?;
    let aim = Aim::of(node, &tree, model_of(screen));
    match word(arguments, "is").unwrap_or("there") {
        "there" => Ok(Claim::There(aim)),
        "enabled" => Ok(Claim::Enabled(aim)),
        "disabled" => Ok(Claim::Disabled(aim)),
        "value" if node.secret => Err("The value of a password field is not compared.".to_owned()),
        "value" => Ok(Claim::Value(aim, node.value.clone())),
        other => Err(format!("is takes {}, not {other}.", STATES.join(", "))),
    }
}
