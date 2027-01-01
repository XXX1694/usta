mod adb;
mod by_cable;
mod devicectl;
mod screen;

use std::env;
use std::time::Duration;

use ade_core::{Program, find_program};

use crate::android::Sdk;
use crate::error::DeviceError;

pub(crate) use adb::is_a_serial;
pub use adb::parse_adb_phones;
pub(crate) use by_cable::IphoneByCable;
pub use devicectl::parse_iphones;
pub use screen::{IphoneScreen, SCREEN_FLAG, serve_screen};

const XCRUN: &str = "xcrun";
const ONLY_BY_CABLE: &str = "The screen of an iPhone is seen only over a cable. Run and the log \
                             work over Wi-Fi too.";
const NO_SCREEN: &str = "Usta cannot show the screen of an iPhone here.";
pub(crate) const PATIENCE: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Make {
    Android,
    Iphone,
}

impl Make {
    pub fn family(self) -> &'static str {
        match self {
            Make::Android => "android",
            Make::Iphone => "ios",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    Cable,
    Wifi,
    Away,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Snag {
    AllowDebugging,
    Offline,
    NoPermissions,
    NotStarted,
    Trust,
    DeveloperMode,
    Away,
    Unlock,
}

impl Snag {
    pub const ALL: [Snag; 8] = [
        Snag::AllowDebugging,
        Snag::Offline,
        Snag::NoPermissions,
        Snag::NotStarted,
        Snag::Trust,
        Snag::DeveloperMode,
        Snag::Away,
        Snag::Unlock,
    ];

    pub fn stops(self) -> bool {
        self != Snag::Unlock
    }

    pub fn told(self) -> &'static str {
        match self {
            Snag::AllowDebugging => "Allow USB debugging on the phone.",
            Snag::Offline => "The phone does not answer. Unlock it, or plug it in again.",
            Snag::NoPermissions => "This computer may not open the phone over USB.",
            Snag::NotStarted => "The phone has not started its system yet.",
            Snag::Trust => "Unlock the iPhone and press Trust.",
            Snag::DeveloperMode => {
                "Turn on Developer Mode on the iPhone: Settings, Privacy & Security."
            }
            Snag::Away => "The phone is not here. Plug it in with a cable.",
            Snag::Unlock => "Unlock the phone.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phone {
    pub make: Make,
    pub serial: String,
    pub name: String,
    pub system: String,
    pub way: Way,
    pub snag: Option<Snag>,
}

impl Phone {
    pub fn id(&self) -> String {
        format!("{}:{}", self.make.family(), self.serial)
    }

    pub fn stopped_by(&self) -> Option<Snag> {
        self.snag.filter(|snag| snag.stops())
    }

    pub fn is_usable(&self) -> bool {
        self.stopped_by().is_none()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoTool {
    Adb,
    Xcode15,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roll {
    pub phones: Vec<Phone>,
    pub lacks: Vec<NoTool>,
}

impl Roll {
    pub fn find(&self, id: &str) -> Option<&Phone> {
        self.phones.iter().find(|phone| phone.id() == id)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Lookout {
    sdk: Option<Sdk>,
    xcrun: Option<Program>,
    screen: Option<Program>,
}

impl Lookout {
    pub fn locate() -> Self {
        Self {
            sdk: Sdk::locate().ok(),
            xcrun: find_program(XCRUN, &[]).map(Program::at),
            screen: env::current_exe()
                .ok()
                .map(|usta| Program::at(usta).with(&[SCREEN_FLAG])),
        }
    }

    pub fn with(sdk: Option<Sdk>, xcrun: Option<Program>) -> Self {
        Self {
            sdk,
            xcrun,
            screen: None,
        }
    }

    #[must_use]
    pub fn screened_by(self, helper: Program) -> Self {
        Self {
            screen: Some(helper),
            ..self
        }
    }

    pub fn screen_of(&self, phone: &Phone) -> Result<IphoneScreen, DeviceError> {
        let refused = |why: &str| Err(DeviceError::Refused(why.to_owned()));
        if let Some(snag) = phone.stopped_by() {
            return refused(snag.told());
        }
        if phone.way != Way::Cable {
            return refused(ONLY_BY_CABLE);
        }
        match &self.screen {
            Some(helper) => Ok(IphoneScreen::of(phone, helper.clone())),
            None => refused(NO_SCREEN),
        }
    }

    pub fn sdk(&self) -> Option<&Sdk> {
        self.sdk.as_ref()
    }

    pub fn xcrun(&self) -> Option<&Program> {
        self.xcrun.as_ref()
    }

    pub fn look(&self, makes: &[Make]) -> Roll {
        let mut roll = Roll::default();
        for make in makes {
            let seen = match make {
                Make::Android => self.androids(),
                Make::Iphone => self.iphones(),
            };
            match seen {
                Ok(phones) => roll.phones.extend(phones),
                Err(Some(lack)) => roll.lacks.push(lack),
                Err(None) => {}
            }
        }
        roll
    }

    fn androids(&self) -> Result<Vec<Phone>, Option<NoTool>> {
        let sdk = self.sdk.as_ref().ok_or(Some(NoTool::Adb))?;
        sdk.phones().map_err(|error| {
            tracing::debug!(%error, "phones could not be listed by adb");
            error.is_missing_tool().then_some(NoTool::Adb)
        })
    }

    fn iphones(&self) -> Result<Vec<Phone>, Option<NoTool>> {
        let xcrun = self.xcrun.as_ref().ok_or(Some(NoTool::Xcode15))?;
        devicectl::iphones(xcrun).map_err(|error| {
            tracing::debug!(%error, "phones could not be listed by devicectl");
            lacks_devicectl(&error).then_some(NoTool::Xcode15)
        })
    }
}

fn lacks_devicectl(error: &DeviceError) -> bool {
    let said = error.to_string().to_lowercase();
    said.contains("unable to find utility") || said.contains("active developer")
}
