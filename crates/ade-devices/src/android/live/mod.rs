mod asks;
mod glass;
mod hand;
mod source;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};
use tokio::sync::mpsc::unbounded_channel;

use self::asks::{Carrier, Lately};
use self::glass::Glass;
use super::avd::Avd;
use super::controller::Controller;
use super::device::AndroidDevice;
use super::door::Door;
use super::grpc::{Channel, Fault, in_time};
use super::keys::Keys;
use super::link::Link;
use crate::live::{Button, Grip, Live, Pace, Source, State, Turn, polled};

const NAME: &str = "Emulator stream";
const THREAD: &str = "usta-android";
const PATIENCE: Duration = Duration::from_secs(6);
const NOT_LET_IN: u32 = 16;
const UNKNOWN_CALL: u32 = 12;
const INSTEAD: &str = "so Usta takes one screenshot after another.";
const BUTTONS: [Button; 4] = [Button::Back, Button::Home, Button::Recents, Button::Lock];

pub(super) fn over(link: &Link) -> Live {
    let door = Door::of(link);
    let avd = door
        .as_ref()
        .map(|door| Avd::behind(door, link))
        .unwrap_or_default();
    let opened = door
        .map_err(|shut| shut.to_string())
        .and_then(|door| tried(&door).map(|held| (door, held)));
    let live = match opened {
        Ok((door, held)) => stream(link, door, held, &avd),
        Err(why) => {
            tracing::info!(why, serial = link.serial(), "no live stream of an emulator");
            let device = AndroidDevice::over(link.clone());
            let why = format!("{why}, {INSTEAD}");
            polled(Arc::new(Mutex::new(Box::new(device))), &avd.model, &why)
        }
    };
    match avd.shape {
        Some(shape) => live.shaped(shape),
        None => live,
    }
}

fn runtime() -> std::io::Result<Runtime> {
    Builder::new_current_thread().enable_all().build()
}

fn tried(door: &Door) -> Result<Turn, String> {
    let trying = async {
        let controller = Controller(Channel::open(door).await?);
        let mut glass = Glass::open(&controller, Pace::Low).await?;
        glass.next().await.map(|(_, told)| told.held)
    };
    runtime()
        .map_err(Fault::from)
        .and_then(|runtime| runtime.block_on(in_time(trying, PATIENCE)))
        .map_err(|fault| {
            tracing::debug!(%fault, "the stream of an emulator could not be opened");
            let why = match fault {
                Fault::Refused {
                    code: NOT_LET_IN, ..
                } => "This emulator does not let Usta in",
                Fault::Refused {
                    code: UNKNOWN_CALL, ..
                } => "This emulator is too old for a live stream",
                _ => "This emulator's live stream does not answer",
            };
            why.to_owned()
        })
}

fn stream(link: &Link, door: Door, held: Turn, avd: &Avd) -> Live {
    let grip = Grip {
        fingers: 2,
        types: true,
        turns: true,
        buttons: BUTTONS.to_vec(),
        ..Grip::default()
    };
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
    let (live, feed) = Live::open(&avd.model, Source::best(NAME, grip), move |act, _| {
        carrier.carry(act)
    });
    let source = source::Source {
        door,
        feed: feed.clone(),
        asks: heard,
        panel: avd.panel,
        held,
        left: hand::Left::default(),
    };
    let working = thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(move || runtime().map(|runtime| runtime.block_on(source.run())))
        .map(drop);
    if let Err(error) = working {
        tracing::error!(%error, "the live screen of an emulator has no thread");
        feed.say(State::Lost {
            why: error.to_string(),
            retrying: false,
        });
    }
    live
}
