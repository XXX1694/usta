use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ade_board::{Limit, Patience};
use ade_core::SessionId;
use ade_devices::android::{Sdk, is_emulator};
use ade_devices::ios::{Boots, Simctl};
use ade_devices::live::Clock;
use ade_devices::phones::Lookout;
use ade_devices::web::{self, WebDevice};
use ade_devices::{Device, DeviceError, Loans};

use super::cable::AtHand;
use super::lent::Lent;
pub use super::listed::Listed;
use super::listed::spoken;
use super::phones::Phones;

pub const WEB: &str = "web";
const ANDROID: &str = "android";
const IOS: &str = "ios";
const BOOT_PATIENCE: Duration = Duration::from_secs(240);
const BOOTED_BY_USTA: &str = "simulators.json";
const SHOWN_SIMULATORS: usize = 6;
const NO_AVD: &str = "No Android virtual device exists. Create one in Android Studio's Device \
                      Manager.";
const NO_SIMULATOR: &str = "No iOS simulator exists. Add one in Xcode, Settings, Components.";

const NO_PHONES: &str = "No phone is connected here.";

pub trait Machine: Send + Sync + 'static {
    fn list(&self) -> Vec<Listed>;

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError>;

    fn list_for(&self, _whose: Option<SessionId>) -> Vec<Listed> {
        self.list()
    }

    fn start_for(
        &self,
        _whose: Option<SessionId>,
        device: &str,
    ) -> Result<Box<dyn Device>, DeviceError> {
        self.start(device)
    }

    fn abandon(&self) {}

    fn lets_in(&self, _session: SessionId, _phone: &str) {}

    fn shuts_out(&self, _session: SessionId, _phone: &str) {}

    fn at_hand(&self, _whose: SessionId, _phone: Option<&str>) -> Result<AtHand, DeviceError> {
        Err(DeviceError::Refused(NO_PHONES.to_owned()))
    }

    fn rules(&self) -> Option<Rules> {
        None
    }
}

#[derive(Clone)]
pub struct Rules {
    pub limit: Limit,
    pub patience: Patience,
    pub clock: Clock,
}

#[derive(Clone, Debug, Default)]
pub struct ThisMac {
    loans: Loans,
    one_boot: Arc<Mutex<()>>,
    boots: Boots,
    phones: Phones,
}

impl Machine for ThisMac {
    fn list(&self) -> Vec<Listed> {
        self.list_for(None)
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.start_for(None, device)
    }

    fn list_for(&self, whose: Option<SessionId>) -> Vec<Listed> {
        let web = match web::locate() {
            Ok(_) => Listed::ready(WEB, "a headless browser page, opened with open_app"),
            Err(error) => Listed::missing(WEB, error.to_string()),
        };
        let mut listed = vec![web];
        listed.extend(emulators().unwrap_or_else(|error| missing(ANDROID, &error)));
        listed.extend(simulators().unwrap_or_else(|error| missing(IOS, &error)));
        listed.extend(self.phones.list(whose));
        listed
    }

    fn start_for(
        &self,
        whose: Option<SessionId>,
        device: &str,
    ) -> Result<Box<dyn Device>, DeviceError> {
        let device = device.trim();
        match device.split_once(':') {
            None if device.is_empty() || device == WEB => {
                Ok(Box::new(WebDevice::start_lending(&self.loans)?))
            }
            Some((ANDROID, name)) => self
                .phones
                .android(whose, device, name.trim())
                .unwrap_or_else(|| self.emulator(name.trim())),
            Some((IOS, udid)) => self.phones.iphone(whose, device).unwrap_or_else(|| {
                self.simulator(udid.trim())
                    .map_err(|error| self.phones.why_no_iphone(device).unwrap_or(error))
            }),
            _ => Err(DeviceError::Refused(format!(
                "There is no device {device}. See list_devices."
            ))),
        }
    }

    fn abandon(&self) {
        self.loans.call_in();
    }

    fn lets_in(&self, session: SessionId, phone: &str) {
        self.phones.lets_in(session, phone);
    }

    fn shuts_out(&self, session: SessionId, phone: &str) {
        self.phones.shuts_out(session, phone);
    }

    fn at_hand(&self, whose: SessionId, phone: Option<&str>) -> Result<AtHand, DeviceError> {
        self.phones.at_hand(whose, phone)
    }
}

impl ThisMac {
    pub fn noting_in(home: &Path) -> Self {
        let mac = Self {
            boots: Boots::noted_in(home.join(BOOTED_BY_USTA)),
            ..Self::default()
        };
        let boots = mac.boots.clone();
        thread::spawn(move || {
            if let Ok(simctl) = Simctl::locate() {
                simctl.noting(boots).end_what_was_left_on();
            }
        });
        mac
    }

    #[must_use]
    pub fn seeing_phones_by(self, lookout: Lookout) -> Self {
        Self {
            phones: Phones::seen_by(lookout),
            ..self
        }
    }

    pub fn lacking() -> Vec<Listed> {
        let mut lacking = Vec::new();
        if let Err(error) = web::locate() {
            lacking.extend(missing(WEB, &error));
        }
        if let Err(error) = Sdk::locate() {
            lacking.extend(missing(ANDROID, &error));
        }
        match Simctl::locate() {
            Err(error) => lacking.extend(missing(IOS, &error)),
            Ok(simctl) if !simctl.has_axe() => lacking.extend(missing(IOS, &no_axe())),
            Ok(_) => {}
        }
        lacking
    }
}

fn no_axe() -> DeviceError {
    DeviceError::missing("axe", ade_devices::ios::AXE_HINT)
}

fn missing(family: &str, error: &DeviceError) -> Vec<Listed> {
    vec![Listed::missing(family, error.to_string())]
}

fn emulators() -> Result<Vec<Listed>, DeviceError> {
    let sdk = Sdk::locate()?;
    let mut listed: Vec<Listed> = sdk
        .running()?
        .into_iter()
        .map(|running| {
            let about = format!("a running emulator, {}", running.state);
            let id = format!("{ANDROID}:{}", running.serial);
            let listed = Listed::ready(id, about).already_on();
            match sdk.avd_behind(&running.serial) {
                Some(avd) => listed.named(spoken(&avd)),
                None => listed,
            }
        })
        .collect();
    match sdk.avds() {
        Ok(avds) => listed.extend(avds.into_iter().map(|avd| {
            let about = "an emulator, started without a window when asked";
            Listed::ready(format!("{ANDROID}:{avd}"), about)
        })),
        Err(error) if listed.is_empty() => return Err(error),
        Err(_) => {}
    }
    if listed.is_empty() {
        listed.push(Listed::missing(ANDROID, NO_AVD));
    }
    Ok(listed)
}

fn simulators() -> Result<Vec<Listed>, DeviceError> {
    let simctl = Simctl::locate()?;
    if !simctl.has_axe() {
        return Err(no_axe());
    }
    let mut known = simctl.simulators()?;
    known.sort_by_key(|simulator| !simulator.booted);
    let mut listed: Vec<Listed> = known
        .into_iter()
        .take(SHOWN_SIMULATORS)
        .map(|simulator| {
            let state = if simulator.booted { ", booted" } else { "" };
            let about = format!("{}, {}{state}", simulator.name, simulator.runtime);
            let listed = Listed::ready(format!("{IOS}:{}", simulator.udid), about);
            let listed = listed.named(simulator.name);
            if simulator.booted {
                listed.already_on()
            } else {
                listed
            }
        })
        .collect();
    if listed.is_empty() {
        listed.push(Listed::missing(IOS, NO_SIMULATOR));
    }
    Ok(listed)
}

impl ThisMac {
    fn emulator(&self, name: &str) -> Result<Box<dyn Device>, DeviceError> {
        let sdk = Sdk::locate()?.lending(self.loans.clone());
        if is_emulator(name) {
            return Ok(Box::new(sdk.attach(name)?));
        }
        let one_boot = self.one_boot.lock().unwrap_or_else(PoisonError::into_inner);
        let serial = sdk.boot(name, BOOT_PATIENCE)?;
        if !sdk.has_started(&serial) {
            return Ok(Box::new(sdk.attach(&serial)?));
        }
        let (soon, leaving) = (sdk.clone(), serial.clone());
        let loan = self.loans.lend(move || {
            let _ = soon.shut_down_unwaited(&leaving);
        });
        drop(one_boot);
        let device = match sdk.attach(&serial) {
            Ok(device) => Box::new(device),
            Err(error) => {
                let _ = sdk.shut_down(&serial);
                return Err(error);
            }
        };
        let give_back = move || sdk.shut_down(&serial);
        Ok(Box::new(Lent::of(device, loan, give_back)))
    }

    fn simulator(&self, udid: &str) -> Result<Box<dyn Device>, DeviceError> {
        let simctl = Simctl::locate()?
            .noting(self.boots.clone())
            .lending(self.loans.clone());
        if !simctl.has_axe() {
            return Err(no_axe());
        }
        simctl.end_what_was_left_on();
        let known = simctl.simulators()?;
        let wanted = known
            .iter()
            .find(|simulator| simulator.udid.eq_ignore_ascii_case(udid))
            .ok_or_else(|| DeviceError::Refused(format!("There is no simulator {udid}.")))?;
        if wanted.booted {
            return Ok(Box::new(simctl.attach(udid)?));
        }
        let udid = wanted.udid.clone();
        let Some(loan) = simctl.boot(&udid, BOOT_PATIENCE)? else {
            return Ok(Box::new(simctl.attach(&udid)?));
        };
        let device = match simctl.attach(&udid) {
            Ok(device) => Box::new(device),
            Err(error) => {
                let _ = simctl.shut_down(&udid);
                return Err(error);
            }
        };
        let give_back = move || simctl.shut_down(&udid);
        Ok(Box::new(Lent::of(device, loan, give_back)))
    }
}
