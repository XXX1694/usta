#[cfg(target_os = "macos")]
mod capture;
#[cfg(any(test, target_os = "macos"))]
mod choice;
mod helper;
mod keeper;
#[cfg(any(test, target_os = "macos"))]
mod serve;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod shot;
#[cfg(test)]
mod tests;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod wire;

use std::fmt;
use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::Program;

use self::keeper::{Event, Keeper, Patience, Phone};
use super::Phone as Seen;
use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{Feed, Grip, Live, Source, State};
use crate::tree::Node;

pub const SCREEN_FLAG: &str = "--iphone-screen";

const NAME: &str = "Its own screen over the cable";
const PLATFORM: &str = "ios";
const KEEPS: &str = "usta-iphone-screen";
const WISHES: &str = "usta-iphone-wishes";
const LOOK: Duration = Duration::from_millis(15);
const STILL_WITHIN: Duration = Duration::from_secs(20);
const NO_TOUCH: &str = "An iPhone cannot be read or touched from here, only looked at.";
const NOT_FOR_AGENTS: &str = "Only the person takes a picture of an iPhone: other apps may be on \
                              its screen.";
const NO_PICTURE: &str = "The iPhone gave no picture in time.";

pub fn serve_screen(udid: &str, name: &str) -> Result<(), DeviceError> {
    #[cfg(target_os = "macos")]
    return capture::serve(udid, name);
    #[cfg(not(target_os = "macos"))]
    return Err(DeviceError::Refused(format!(
        "no screen of {name} ({udid}): iPhones are seen on a Mac only"
    )));
}

pub struct IphoneScreen {
    live: Live,
    udid: String,
    tell: Mutex<Sender<Event>>,
}

impl fmt::Debug for IphoneScreen {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("IphoneScreen")
            .field("udid", &self.udid)
            .finish_non_exhaustive()
    }
}

fn named(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(error) = thread::Builder::new().name(name.to_owned()).spawn(work) {
        tracing::error!(%error, name, "the screen of an iPhone has no thread");
    }
}

fn refused<T>(why: &str) -> Result<T, DeviceError> {
    Err(DeviceError::Refused(why.to_owned()))
}

impl IphoneScreen {
    pub fn of(phone: &Seen, helper: Program) -> Self {
        Self::waiting(phone, helper, Patience::default())
    }

    fn waiting(phone: &Seen, helper: Program, patience: Patience) -> Self {
        let source = Source::best(NAME, Grip::default());
        let nothing = |_, _: &Feed| Ok(());
        let (live, feed) = Live::open(&phone.system, source, nothing);
        let (tell, events) = channel();
        let shown = Phone {
            helper,
            udid: phone.serial.clone(),
            name: phone.name.clone(),
        };
        let keeper = Keeper::of(shown, feed.clone(), tell.clone(), patience);
        let wishes = tell.clone();
        named(WISHES, move || keeper::forwards(&feed, &wishes));
        named(KEEPS, move || keeper.keeps(&events));
        Self {
            live,
            udid: phone.serial.clone(),
            tell: Mutex::new(tell),
        }
    }

    fn number(&self) -> u64 {
        let pictures = self.live.pictures();
        let number = pictures.borrow().as_ref().map(|picture| picture.number);
        number.unwrap_or_default()
    }

    fn asks_again(&self) {
        let tell = self.tell.lock();
        let tell = tell.unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = tell.send(Event::Again);
    }
}

impl Device for IphoneScreen {
    fn platform(&self) -> &'static str {
        PLATFORM
    }

    fn label(&self) -> String {
        self.udid.clone()
    }

    fn live(&self) -> Option<Live> {
        Some(self.live.clone())
    }

    fn is_only_shown(&self) -> bool {
        true
    }

    fn still(&mut self) -> Result<Frame, DeviceError> {
        let known = self.number();
        let _awake = self.live.keep_awake();
        self.asks_again();
        let deadline = Instant::now() + STILL_WITHIN;
        loop {
            let newest = self.live.pictures().borrow().clone();
            if let Some(picture) = newest.filter(|picture| picture.number > known) {
                return shot::still(&picture);
            }
            let state = self.live.status().borrow().state.clone();
            match state {
                State::Lost { why, .. } | State::Closed(why) => return refused(&why),
                State::Starting(_) | State::Live if Instant::now() >= deadline => {
                    return refused(NO_PICTURE);
                }
                State::Starting(_) | State::Live => thread::sleep(LOOK),
            }
        }
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        refused(NO_TOUCH)
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        refused(NO_TOUCH)
    }

    fn tap(&mut self, _: &Target) -> Result<(), DeviceError> {
        refused(NO_TOUCH)
    }

    fn type_text(&mut self, _: &str, _: Option<&str>) -> Result<(), DeviceError> {
        refused(NO_TOUCH)
    }

    fn key(&mut self, _: Key) -> Result<(), DeviceError> {
        refused(NO_TOUCH)
    }

    fn swipe(&mut self, _: (i32, i32), _: (i32, i32)) -> Result<(), DeviceError> {
        refused(NO_TOUCH)
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        refused(NOT_FOR_AGENTS)
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        self.live.close();
        Ok(())
    }
}
