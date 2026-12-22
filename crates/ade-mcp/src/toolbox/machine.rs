use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ade_devices::android::{Sdk, is_emulator};
use ade_devices::ios::{Boots, Simctl};
use ade_devices::live::{Area, Live};
use ade_devices::web::{self, WebDevice};
use ade_devices::{Device, DeviceError, Frame, Key, Loan, Loans, Node, Target};

pub const WEB: &str = "web";
const ANDROID: &str = "android";
const IOS: &str = "ios";
const BOOT_PATIENCE: Duration = Duration::from_secs(240);
const BOOTED_BY_USTA: &str = "simulators.json";
const SHOWN_SIMULATORS: usize = 6;
const NO_AVD: &str = "No Android virtual device exists. Create one in Android Studio's Device \
                      Manager.";
const NO_SIMULATOR: &str = "No iOS simulator exists. Add one in Xcode, Settings, Components.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub about: String,
    pub ready: bool,
}

impl Listed {
    pub fn ready(id: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            about: about.into(),
            ready: true,
        }
    }

    pub fn missing(id: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            about: about.into(),
            ready: false,
        }
    }

    pub fn line(&self) -> String {
        let mark = if self.ready { "ready" } else { "not available" };
        format!("{} ({mark}): {}", self.id, self.about)
    }
}

pub trait Machine: Send + Sync + 'static {
    fn list(&self) -> Vec<Listed>;

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError>;

    fn abandon(&self) {}
}

#[derive(Clone, Debug, Default)]
pub struct ThisMac {
    loans: Loans,
    one_boot: Arc<Mutex<()>>,
    boots: Boots,
}

impl Machine for ThisMac {
    fn list(&self) -> Vec<Listed> {
        let web = match web::locate() {
            Ok(_) => Listed::ready(WEB, "a headless browser page, opened with open_app"),
            Err(error) => Listed::missing(WEB, error.to_string()),
        };
        let mut listed = vec![web];
        listed.extend(emulators().unwrap_or_else(|error| missing(ANDROID, &error)));
        listed.extend(simulators().unwrap_or_else(|error| missing(IOS, &error)));
        listed
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        let device = device.trim();
        match device.split_once(':') {
            None if device.is_empty() || device == WEB => {
                Ok(Box::new(WebDevice::start_lending(&self.loans)?))
            }
            Some((ANDROID, name)) => self.emulator(name.trim()),
            Some((IOS, udid)) => self.simulator(udid.trim()),
            _ => Err(DeviceError::Refused(format!(
                "There is no device {device}. See list_devices."
            ))),
        }
    }

    fn abandon(&self) {
        self.loans.call_in();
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
            Listed::ready(format!("{ANDROID}:{}", running.serial), about)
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
            Listed::ready(format!("{IOS}:{}", simulator.udid), about)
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
        Ok(Box::new(Lent {
            device,
            give_back: Box::new(move || sdk.shut_down(&serial)),
            _loan: loan,
        }))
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
        let (soon, leaving) = (simctl.clone(), udid.clone());
        let loan = self.loans.lend(move || {
            let _ = soon.shut_down_unwaited(&leaving);
        });
        let ready = simctl
            .boot(&udid, BOOT_PATIENCE)
            .and_then(|()| simctl.attach(&udid));
        let device = match ready {
            Ok(device) => Box::new(device),
            Err(error) => {
                let _ = simctl.shut_down(&udid);
                return Err(error);
            }
        };
        Ok(Box::new(Lent {
            device,
            give_back: Box::new(move || simctl.shut_down(&udid)),
            _loan: loan,
        }))
    }
}

struct Lent {
    device: Box<dyn Device>,
    give_back: Box<dyn Fn() -> Result<(), DeviceError> + Send>,
    _loan: Loan,
}

impl Device for Lent {
    fn platform(&self) -> &'static str {
        self.device.platform()
    }

    fn label(&self) -> String {
        self.device.label()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        self.device.open(target)
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        self.device.tree()
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.device.tap(target)
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.device.type_text(text, into)
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.device.key(key)
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.device.swipe(from, to)
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        self.device.screenshot()
    }

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        self.device.frame()
    }

    fn rest(&mut self) {
        self.device.rest();
    }

    fn live(&self) -> Option<Live> {
        self.device.live()
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        self.device.place_of(target)
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        self.device.touch_size()
    }

    fn problems(&mut self) -> Vec<String> {
        self.device.problems()
    }

    fn crashed(&mut self) -> bool {
        self.device.crashed()
    }

    fn lent(&self) -> bool {
        true
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        self.device.stop()?;
        (self.give_back)()
    }
}

#[cfg(test)]
mod tests {
    use ade_devices::{Device, DeviceError, Frame, Key, Loans, Node, Target};

    use super::Lent;

    struct Phone;

    impl Device for Phone {
        fn platform(&self) -> &'static str {
            "ios"
        }

        fn label(&self) -> String {
            "phone".to_owned()
        }

        fn open(&mut self, _: &str) -> Result<(), DeviceError> {
            Ok(())
        }

        fn tree(&mut self) -> Result<Node, DeviceError> {
            Ok(Node::new("screen"))
        }

        fn tap(&mut self, _: &Target) -> Result<(), DeviceError> {
            Ok(())
        }

        fn type_text(&mut self, _: &str, _: Option<&str>) -> Result<(), DeviceError> {
            Ok(())
        }

        fn key(&mut self, _: Key) -> Result<(), DeviceError> {
            Ok(())
        }

        fn swipe(&mut self, _: (i32, i32), _: (i32, i32)) -> Result<(), DeviceError> {
            Ok(())
        }

        fn screenshot(&mut self) -> Result<Frame, DeviceError> {
            Ok(Frame::png(Vec::new()))
        }

        fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
            Ok((402, 874))
        }

        fn stop(&mut self) -> Result<(), DeviceError> {
            Ok(())
        }
    }

    #[test]
    fn a_device_booted_by_usta_takes_touches_like_any_other() {
        let mut lent = Lent {
            device: Box::new(Phone),
            give_back: Box::new(|| Ok(())),
            _loan: Loans::default().lend(|| {}),
        };

        assert!(matches!(lent.touch_size(), Ok((402, 874))));
    }
}
