use std::sync::{Arc, MutexGuard};
use std::time::Duration;

use ade_bridge::Asked;
use ade_devices::live::Calm;
use ade_devices::{Device, DeviceError, Target};
use serde_json::Value;

use super::acts::{Deed, Draft};
use super::bench::Bench;
use super::handle::{advice, word};
use super::machine::WEB;
use super::screen::{Focus, Screen};
use crate::gatekeeper::Signal;
use crate::reply::Reply;

const PATIENCE: Duration = Duration::from_secs(4);
pub(super) const HELD: &str = "The person is using this device now. Wait a little, then read the screen \
                    again with get_accessibility_tree before you go on.";
const CHANGED: &str = "The person used this device after you last read the screen. Read it again \
                       with get_accessibility_tree before you go on.";
const NOT_TYPED: &str = "It could not be typed. Read the screen again with \
                         get_accessibility_tree, then try once more.";
const CRASHED: &str = " The page crashed: start the device again with device_start.";

pub(super) struct Used<T> {
    pub value: T,
    pub platform: &'static str,
    pub screen: Arc<Screen>,
    crashed: bool,
}

impl<T> Used<T> {
    pub(super) fn into<U>(self, change: impl FnOnce(T) -> U) -> Used<U> {
        Used {
            value: change(self.value),
            platform: self.platform,
            screen: self.screen,
            crashed: self.crashed,
        }
    }

    pub(super) fn has_crashed(&self) -> bool {
        self.crashed
    }

    pub(super) fn reply(&self, text: impl Into<String>) -> Reply {
        let mut text = text.into();
        if self.crashed {
            text.push_str(CRASHED);
        }
        Reply::ok(text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Manners {
    OnlyLooks,
    BeginsAnew,
    GoesOnFromTheTree,
}

pub(super) enum Aim {
    Nowhere(Deed),
    At(Deed, Target),
    Across((i32, i32), (i32, i32)),
}

pub(super) struct Plan {
    pub aim: Aim,
    pub words: String,
    pub focus: Focus,
    pub hides: Option<String>,
}

impl Plan {
    pub(super) fn new(aim: Aim, words: impl Into<String>) -> Self {
        Self {
            aim,
            words: words.into(),
            focus: Focus::Unknown,
            hides: None,
        }
    }
}

pub(super) fn pick(bench: &Bench, arguments: &Value) -> Result<Arc<Screen>, String> {
    let work = bench.work();
    work.chosen(word(arguments, "device"))
        .map(Arc::clone)
        .map_err(advice)
}

pub(super) fn let_through(screen: &Screen, manners: Manners) -> Result<(), String> {
    if manners == Manners::OnlyLooks {
        return Ok(());
    }
    if let Some(why) = screen.lent_to_a_run() {
        return Err(why.to_owned());
    }
    if !screen.live.hold().wait_until_free(PATIENCE) {
        return Err(HELD.to_owned());
    }
    if manners == Manners::GoesOnFromTheTree && screen.was_touched_since_the_look() {
        return Err(CHANGED.to_owned());
    }
    Ok(())
}

fn admitted(screen: &Screen, manners: Manners) -> Result<MutexGuard<'_, Box<dyn Device>>, String> {
    loop {
        let_through(screen, manners)?;
        let device = screen.device();
        if manners == Manners::OnlyLooks || !screen.live.hold().is_held() {
            let_through(screen, manners)?;
            return Ok(device);
        }
    }
}

fn told(why: String, hides: Option<&str>) -> String {
    match hides {
        Some(hidden) if why.contains(hidden) => NOT_TYPED.to_owned(),
        _ => why,
    }
}

pub(super) fn looks_afterwards(asked: &Asked) -> bool {
    asked.arguments["look"].as_bool() != Some(false)
}

fn look_where_it_is_now(screen: &Screen) -> Result<(), String> {
    if screen.platform == WEB || !screen.has_an_old_look() {
        return Ok(());
    }
    let_through(screen, Manners::GoesOnFromTheTree)?;
    let looked = screen.settled(Calm::when_nothing_was_done());
    looked.map(drop).map_err(|error| error.to_string())
}

pub(super) fn act<T>(
    bench: &Bench,
    asked: &Asked,
    manners: Manners,
    plan: impl FnOnce(&Screen) -> Plan,
    run: impl FnOnce(&mut dyn Device) -> Result<T, DeviceError>,
) -> Result<Used<T>, String> {
    let screen = pick(bench, &asked.arguments)?;
    if manners == Manners::GoesOnFromTheTree && word(&asked.arguments, "ref").is_some() {
        look_where_it_is_now(&screen)?;
    }
    let (done, crashed) = {
        let mut device = admitted(&screen, manners)?;
        let Plan {
            aim,
            words,
            focus,
            hides,
        } = plan(&screen);
        let place = |device: &dyn Device, (x, y): (i32, i32)| {
            let area = device.place_of(&Target::Point { x, y });
            area.map(|area| area.center())
        };
        let (deed, target) = match aim {
            Aim::Nowhere(deed) => (deed, None),
            Aim::At(deed, target) => (deed, Some(target)),
            Aim::Across(from, to) => {
                let ends = place(device.as_ref(), from).zip(place(device.as_ref(), to));
                (Deed::Swipe { ends }, None)
            }
        };
        let area = target.as_ref().and_then(|at| device.place_of(at));
        let begun = bench.acts.begin(
            asked.tool_use.as_deref(),
            Draft {
                screen: screen.id.clone(),
                deed,
                area,
                words,
            },
        );
        let moves = manners != Manners::OnlyLooks;
        if moves {
            screen.move_focus(Focus::Unknown);
            screen.eyes.open(&screen.live);
            if !looks_afterwards(asked) {
                screen.acted_unseen();
            }
        }
        let done = run(device.as_mut()).map_err(|error| told(error.to_string(), hides.as_deref()));
        match &done {
            Ok(_) => {
                if moves {
                    screen.move_focus(focus);
                }
                let found = target.filter(|_| area.is_none());
                begun.landed(found.and_then(|at| device.place_of(&at)));
            }
            Err(why) => begun.failed(why.clone()),
        }
        (done, device.crashed())
    };
    let value = done?;
    let signal = if manners == Manners::OnlyLooks {
        Signal::Look
    } else {
        Signal::Act
    };
    let mut work = bench.work();
    let _ = work.gate.signal(signal);
    if crashed {
        let _ = work.gate.signal(Signal::Crash);
    }
    Ok(Used {
        value,
        platform: screen.platform,
        screen,
        crashed,
    })
}
