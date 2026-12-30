mod again;
mod asks;
mod glass;
mod hand;
mod source;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use self::again::Again;
use self::asks::{Ask, Carrier, Lately};
use self::glass::Glass;
use super::avd::Avd;
use super::controller::Controller;
use super::device::AndroidDevice;
use super::door::{Door, Shut};
use super::grpc::{Channel, Fault, in_time};
use super::keys::Keys;
use super::link::Link;
use super::phone;
use crate::live::{Button, Feed, Grip, Live, Pace, Source, State, Turn, polled, standing_in};

const NAME: &str = "Emulator stream";
const THREAD: &str = "usta-android";
const PATIENCE: Duration = Duration::from_secs(6);
const NOT_LET_IN: u32 = 16;
const UNKNOWN_CALL: u32 = 12;
const INSTEAD: &str = "screenshots instead";
const FOR_NOW: &str = "screenshots for now";
const NO_STREAM: &str = "A phone has no live stream here";
const STILL_STARTING: &str = "Android is still starting";
const BUTTONS: [Button; 4] = [Button::Back, Button::Home, Button::Recents, Button::Lock];

pub(super) fn over(link: &Link) -> Live {
    if link.is_a_phone() {
        return of_a_phone(link);
    }
    let door = Door::of(link);
    let avd = door
        .as_ref()
        .map(|door| Avd::behind(door, link))
        .unwrap_or_default();
    let opened = door.and_then(|door| tried(&door, PATIENCE).map(|held| (door, held)));
    let live = match opened {
        Ok((door, held)) => streamed(link, door, held, &avd),
        Err(shut) => pictured(link, &shut, &avd),
    };
    match avd.shape {
        Some(shape) => live.shaped(shape),
        None => live,
    }
}

fn runtime() -> std::io::Result<Runtime> {
    Builder::new_current_thread().enable_all().build()
}

fn tried(door: &Door, patience: Duration) -> Result<Turn, Shut> {
    let trying = async {
        let controller = Controller(Channel::open(door).await?);
        let mut glass = Glass::open(&controller, Pace::Low).await?;
        glass.next().await.map(|(_, told)| told.held)
    };
    runtime()
        .map_err(Fault::from)
        .and_then(|runtime| runtime.block_on(in_time(trying, patience)))
        .map_err(|fault| {
            tracing::debug!(%fault, "the stream of an emulator could not be opened");
            match fault {
                Fault::Refused {
                    code: NOT_LET_IN, ..
                } => Shut::for_good("This emulator does not let Usta in"),
                Fault::Refused {
                    code: UNKNOWN_CALL, ..
                } => Shut::for_good("This emulator is too old for a live stream"),
                _ => Shut::for_now("This emulator's live stream does not answer"),
            }
        })
}

fn is_starting(link: &Link) -> bool {
    let said = link.shell(&["getprop", "sys.boot_completed"], super::QUICK);
    said.is_ok_and(|said| said.trim() != "1")
}

fn why_there_are_screenshots(shut: &Shut, is_starting: bool) -> String {
    if is_starting {
        format!("{STILL_STARTING}, {FOR_NOW}")
    } else if shut.is_for_good {
        format!("{shut}, {INSTEAD}")
    } else {
        format!("{shut}, {FOR_NOW}")
    }
}

fn pictured(link: &Link, shut: &Shut, avd: &Avd) -> Live {
    tracing::info!(why = %shut, serial = link.serial(), "no live stream of an emulator");
    let device = AndroidDevice::over(link.clone().reading_slowly());
    let is_starting = is_starting(link);
    let why = why_there_are_screenshots(shut, is_starting);
    let (live, stand_in) = standing_in(Arc::new(Mutex::new(Box::new(device))), &avd.model, &why);
    if is_starting || !shut.is_for_good {
        let again = Again {
            link: link.clone(),
            stand_in,
            likeness: live.likeness(),
        };
        works_on_its_own(live.feed(), move || again.run());
    }
    live
}

fn of_a_phone(link: &Link) -> Live {
    let device = AndroidDevice::over(link.clone()).in_a_hand();
    let phone = phone::described(link);
    let why = format!("{NO_STREAM}, {INSTEAD}");
    let live = polled(Arc::new(Mutex::new(Box::new(device))), &phone.model, &why);
    match phone.shape {
        Some(shape) => live.shaped(shape),
        None => live,
    }
}

fn best() -> Source {
    let grip = Grip {
        fingers: 2,
        types: true,
        turns: true,
        buttons: BUTTONS.to_vec(),
        ..Grip::default()
    };
    Source::best(NAME, grip)
}

fn carrier(link: &Link, avd: &Avd) -> (Carrier, UnboundedReceiver<Ask>) {
    let (asks, heard) = unbounded_channel();
    let carrier = Carrier {
        asks,
        link: link.clone(),
        keys: if avd.has_keyboard {
            Keys::Wired
        } else {
            Keys::Missing(link.clone())
        },
        lately: Lately::default(),
    };
    (carrier, heard)
}

fn played(door: Door, held: Turn, avd: &Avd, feed: Feed, heard: UnboundedReceiver<Ask>) {
    let source = source::Source {
        door,
        feed: feed.clone(),
        asks: heard,
        panel: avd.panel,
        held,
        left: hand::Left::default(),
    };
    match runtime() {
        Ok(runtime) => runtime.block_on(source.run()),
        Err(error) => is_lost(&feed, &error),
    }
}

fn is_lost(feed: &Feed, error: &std::io::Error) {
    tracing::error!(%error, "the live screen of an emulator has no thread");
    feed.say(State::Lost {
        why: error.to_string(),
        retrying: false,
    });
}

fn works_on_its_own(feed: &Feed, work: impl FnOnce() + Send + 'static) {
    let working = thread::Builder::new().name(THREAD.to_owned()).spawn(work);
    if let Err(error) = working {
        is_lost(feed, &error);
    }
}

fn streamed(link: &Link, door: Door, held: Turn, avd: &Avd) -> Live {
    let (carrier, heard) = carrier(link, avd);
    let (live, feed) = Live::open(&avd.model, best(), move |act, _| carrier.carry(act));
    let (showing, avd) = (feed.clone(), avd.clone());
    works_on_its_own(&feed, move || played(door, held, &avd, showing, heard));
    live
}
