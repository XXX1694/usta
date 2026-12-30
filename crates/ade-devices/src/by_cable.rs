use std::path::Path;

use crate::android::{AndroidByCable, Sdk};
use crate::error::DeviceError;
use crate::logbook::Entry;
use crate::phones::{IphoneByCable, Lookout, Make};

const NO_XCODE: &str = "Xcode 15 or newer";
const NO_CLEARING: &str = "On an iPhone the data of an app goes only together with the app.";
const NO_LOG: &str = "The log of an app on an iPhone is what its run prints. Start it with \
                      device_run first.";

#[derive(Clone, Debug)]
enum Way {
    Android(AndroidByCable),
    Iphone(IphoneByCable),
}

#[derive(Clone, Debug)]
pub struct ByCable(Way);

fn refused<T>(why: &str) -> Result<T, DeviceError> {
    Err(DeviceError::Refused(why.to_owned()))
}

impl ByCable {
    pub fn to(lookout: &Lookout, make: Make, serial: &str) -> Result<Self, DeviceError> {
        Ok(Self(match make {
            Make::Android => {
                let sdk = lookout.sdk().cloned().map_or_else(Sdk::locate, Ok)?;
                Way::Android(sdk.by_cable(serial)?)
            }
            Make::Iphone => {
                let missing = || DeviceError::missing("devicectl", NO_XCODE);
                let xcrun = lookout.xcrun().ok_or_else(missing)?;
                Way::Iphone(IphoneByCable::of(xcrun, serial)?)
            }
        }))
    }

    pub fn make(&self) -> Make {
        match &self.0 {
            Way::Android(_) => Make::Android,
            Way::Iphone(_) => Make::Iphone,
        }
    }

    pub fn installs(&self, build: &Path) -> Result<(), DeviceError> {
        match &self.0 {
            Way::Android(phone) => phone.installs(build),
            Way::Iphone(phone) => phone.installs(build),
        }
    }

    pub fn removes(&self, app: &str) -> Result<(), DeviceError> {
        match &self.0 {
            Way::Android(phone) => phone.removes(app),
            Way::Iphone(phone) => phone.removes(app),
        }
    }

    pub fn clears(&self, app: &str) -> Result<(), DeviceError> {
        match &self.0 {
            Way::Android(phone) => phone.clears(app),
            Way::Iphone(_) => refused(NO_CLEARING),
        }
    }

    pub fn log(&self, app: &str) -> Result<Vec<Entry>, DeviceError> {
        match &self.0 {
            Way::Android(phone) => phone.log(app),
            Way::Iphone(_) => refused(NO_LOG),
        }
    }
}
