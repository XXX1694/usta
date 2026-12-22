use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ade_bridge::Asked;
use ade_devices::live::{Calm, Rest};
use ade_devices::{DeviceError, Node};

use super::acting::{Used, looks_afterwards};
use super::bench::Bench;
use super::changes::{Changes, changes, covered, hidden};
use super::machine::WEB;
use super::screen::Screen;
use crate::gatekeeper::Signal;
use crate::reply::Reply;

const LONGEST: Duration = Duration::from_secs(4);
const BLIND_WAIT: Duration = Duration::from_millis(300);
const LOADING: Duration = Duration::from_millis(30);
const MOST_READINGS: usize = 3;
const MOVING: &str = " It is still moving: read it again if something is missing.";

pub(crate) fn after_opening(platform: &str) -> Calm {
    if platform == WEB {
        return Calm::default();
    }
    Calm {
        react: Duration::from_millis(700),
        quiet: Duration::from_millis(300),
        most: Duration::from_secs(6),
        doubt: Duration::from_millis(1500),
    }
}

pub(crate) struct Settled {
    pub tree: Arc<Node>,
    pub is_moving: bool,
    pub was_blind: bool,
}

impl Screen {
    pub(crate) fn settled(&self, calm: Calm) -> Result<Settled, DeviceError> {
        let begun = Instant::now();
        let until = begun + LONGEST.max(calm.most);
        let before = self.tree();
        let mut has_moved = false;
        for reading in 1.. {
            let react = if has_moved { calm.quiet } else { calm.react };
            let rest = self.eyes.until_quiet(Calm { react, ..calm });
            has_moved |= rest == Rest::Quiet { moved: true };
            if rest == Rest::Blind {
                thread::sleep(BLIND_WAIT);
            }
            let mut device = self.device();
            let has_time = Instant::now() < until;
            let is_loading = device.is_loading();
            if is_loading && has_time {
                drop(device);
                thread::sleep(LOADING);
                continue;
            }
            let touches = self.live.hold().touches();
            let tree = Arc::new(device.tree()?);
            drop(device);
            let is_moving = rest == Rest::Moving || is_loading;
            if !is_moving && has_time && reading < MOST_READINGS && self.eyes.has_stirred() {
                continue;
            }
            let doubt = calm.doubt.saturating_sub(begun.elapsed());
            let is_in_doubt = !has_moved && !is_moving && !doubt.is_zero();
            let movement_is_to_come = || match before.as_deref().map(|it| changes(it, &tree)) {
                Some(Changes::Nothing | Changes::AnotherScreen) => self.eyes.stirs_within(doubt),
                Some(Changes::Few { .. }) | None => false,
            };
            if is_in_doubt && movement_is_to_come() {
                has_moved = true;
                continue;
            }
            self.looked_after_an_act(Arc::clone(&tree), touches);
            return Ok(Settled {
                tree,
                is_moving,
                was_blind: rest == Rest::Blind,
            });
        }
        Err(DeviceError::TimedOut("reading the screen".to_owned()))
    }

    pub(crate) fn covered(&self, mut text: String) -> String {
        covered(&mut text, &self.secrets());
        text
    }

    pub(crate) fn shown(&self, tree: &Node) -> Node {
        hidden(tree.clone(), &self.secrets())
    }
}

pub(super) fn told(screen: &Screen, before: Option<&Node>, now: &Node, is_moving: bool) -> String {
    let shown = screen.shown(now);
    let moving = if is_moving { MOVING } else { "" };
    let told = before.map(|before| changes(&screen.shown(before), &shown));
    match told {
        Some(Changes::Nothing) => format!(" Nothing on the screen changed.{moving}"),
        Some(Changes::Few { lines, kept }) => format!(
            " What changed ({kept} other elements are as before, their references still \
             hold):{moving}\n{}",
            lines.join("\n")
        ),
        Some(Changes::AnotherScreen) | None => {
            format!(" The screen now:{moving}\n{}", shown.outline().trim_end())
        }
    }
}

pub(super) fn answered(
    bench: &Bench,
    asked: &Asked,
    used: &Used<()>,
    said: String,
    calm: Calm,
) -> Reply {
    let screen = &used.screen;
    if !looks_afterwards(asked) {
        screen.acted_unseen(calm);
        return used.reply(said);
    }
    if used.has_crashed() {
        return used.reply(said);
    }
    let before = screen.tree();
    match screen.settled(calm) {
        Ok(now) => {
            let _ = bench.work().gate.signal(Signal::Look);
            used.reply(said + &told(screen, before.as_deref(), &now.tree, now.is_moving))
        }
        Err(error) => used.reply(format!(
            "{said} The screen could not be read ({error}): try get_accessibility_tree."
        )),
    }
}
