#[cfg(any(target_os = "macos", test))]
mod annex;
mod installed;
mod source;
mod started;
#[cfg(test)]
mod tests;
#[cfg(target_os = "macos")]
mod toolbox;
mod wire;

use std::sync::{Arc, Mutex, PoisonError};

use self::installed::Installed;
use self::source::Mirror;
use super::device::AndroidDevice;
use super::link::Link;
use super::live::{FOR_NOW, INSTEAD, works_on_its_own};
use super::phone;
use crate::live::{Live, Picture, standing_in};

const NO_STREAM: &str = "A phone has no live stream here";
const NO_SCRCPY: &str = "A phone has no live stream without scrcpy on this Mac";
const STARTING: &str = "The live stream of the phone is starting";

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{what} could not be read ({code})")]
struct Unreadable {
    what: &'static str,
    code: i32,
}

trait Decoder {
    fn settings(&mut self, bytes: &[u8]) -> Result<(), Unreadable>;
    fn picture(&mut self, bytes: &[u8]) -> Result<Option<Picture>, Unreadable>;
}

type Opens = fn() -> Box<dyn Decoder>;
type Finds = Box<dyn Fn() -> Option<Installed> + Send>;

#[derive(Clone, Debug, Default)]
pub(super) struct Seen(Arc<Mutex<Option<(i32, i32)>>>);

impl Seen {
    pub(super) fn size(&self) -> Option<(i32, i32)> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is(&self, size: Option<(i32, i32)>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = size;
    }
}

#[cfg(target_os = "macos")]
fn decoder() -> Option<Opens> {
    Some(|| Box::<toolbox::Toolbox>::default())
}

#[cfg(not(target_os = "macos"))]
fn decoder() -> Option<Opens> {
    None
}

pub(super) fn of_a_phone(link: &Link) -> Live {
    let opens = decoder().filter(|_| link.streams);
    over(link, opens, Box::new(Installed::here))
}

fn over(link: &Link, opens: Option<Opens>, finds: Finds) -> Live {
    let seen = Seen::default();
    let device = AndroidDevice::over(link.clone()).in_a_hand(seen.clone());
    let phone = phone::described(link);
    let why = match opens {
        None => format!("{NO_STREAM}, {INSTEAD}"),
        Some(_) if finds().is_none() => format!("{NO_SCRCPY}, {INSTEAD}"),
        Some(_) => format!("{STARTING}, {FOR_NOW}"),
    };
    let (live, stand_in) = standing_in(Arc::new(Mutex::new(Box::new(device))), &phone.model, &why);
    if let Some(opens) = opens {
        let mirror = Mirror {
            link: link.clone(),
            stand_in,
            seen,
            panel: phone.panel,
            opens,
            finds,
        };
        works_on_its_own(live.feed(), move || mirror.run());
    }
    match phone.shape {
        Some(shape) => live.shaped(shape),
        None => live,
    }
}
