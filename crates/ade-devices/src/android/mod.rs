mod avd;
mod boot;
mod browser;
mod by_cable;
mod controller;
mod device;
mod door;
mod dump;
mod ending;
mod fence;
mod grpc;
mod heart;
mod input;
mod keys;
mod link;
mod live;
mod mirror;
mod phone;
mod reader;
mod settings;

use std::collections::HashMap;
use std::env;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_core::{Program, find_program};

use crate::error::DeviceError;
use crate::loans::Loans;
use crate::phones::{Phone, parse_adb_phones};

pub(crate) use by_cable::AndroidByCable;
pub use device::AndroidDevice;
pub use dump::parse_dump;

use ending::{end, is_gone_within};
use link::Link;

const QUICK: Duration = Duration::from_secs(15);
const SLOW: Duration = Duration::from_secs(30);
const ADB_HINT: &str = "brew install --cask android-platform-tools";
const EMULATOR_HINT: &str = "install the Android Emulator from Android Studio's SDK Manager";
const SDK_VARIABLES: [&str; 2] = ["ANDROID_HOME", "ANDROID_SDK_ROOT"];
const USUAL_SDK: &str = "Library/Android/sdk";
const REGISTRY: &str = "Library/Caches/TemporaryItems/avd/running";
const FAREWELL: Duration = Duration::from_secs(10);
const EMULATOR_PREFIX: &str = "emulator-";
const LONGEST_PORT: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub serial: String,
    pub state: String,
}

#[derive(Clone, Debug)]
pub struct Sdk {
    adb: Program,
    emulator: Option<Program>,
    loans: Loans,
    started: Arc<Mutex<HashMap<String, Started>>>,
    registry: PathBuf,
    reads_fast: bool,
}

struct Started {
    leader: u32,
    gone: Arc<AtomicBool>,
}

impl Started {
    fn is_gone(&self) -> bool {
        self.gone.load(Ordering::SeqCst)
    }
}

impl fmt::Debug for Started {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Started({})", self.leader)
    }
}

impl Sdk {
    pub fn locate() -> Result<Sdk, DeviceError> {
        Sdk::locate_in(&sdk_roots())
    }

    pub fn locate_in(roots: &[PathBuf]) -> Result<Sdk, DeviceError> {
        let inside =
            |folder: &str| -> Vec<PathBuf> { roots.iter().map(|root| root.join(folder)).collect() };
        let adb = find_program("adb", &inside("platform-tools"))
            .ok_or_else(|| DeviceError::missing("adb", ADB_HINT))?;
        let emulator = find_program("emulator", &inside("emulator"));
        Ok(Sdk::with(Program::at(adb), emulator.map(Program::at)).reading_fast())
    }

    pub fn with(adb: Program, emulator: Option<Program>) -> Sdk {
        Sdk {
            adb,
            emulator,
            loans: Loans::default(),
            started: Arc::default(),
            registry: at_home(REGISTRY).unwrap_or_default(),
            reads_fast: false,
        }
    }

    #[must_use]
    pub fn registered_in(mut self, registry: impl Into<PathBuf>) -> Sdk {
        self.registry = registry.into();
        self
    }

    #[must_use]
    pub fn reading_fast(mut self) -> Sdk {
        self.reads_fast = true;
        self
    }

    #[must_use]
    pub fn lending(mut self, loans: Loans) -> Sdk {
        self.loans = loans;
        self
    }

    pub fn running(&self) -> Result<Vec<Running>, DeviceError> {
        let listed = self.adb.text(&["devices"], QUICK)?;
        Ok(listed.lines().filter_map(running_emulator).collect())
    }

    pub fn phones(&self) -> Result<Vec<Phone>, DeviceError> {
        Ok(parse_adb_phones(&self.adb.text(&["devices", "-l"], QUICK)?))
    }

    pub fn avds(&self) -> Result<Vec<String>, DeviceError> {
        let listed = self.emulator()?.text(&["-list-avds"], QUICK)?;
        Ok(listed
            .lines()
            .map(str::trim)
            .filter(|line| is_avd_name(line))
            .map(str::to_owned)
            .collect())
    }

    pub fn shut_down(&self, serial: &str) -> Result<(), DeviceError> {
        let link = self.link(serial)?;
        let ours = self
            .started()
            .remove(serial)
            .ok_or_else(|| not_ours(serial))?;
        if ours.is_gone() {
            tracing::info!(serial, "the emulator had ended by itself");
            return Ok(());
        }
        let polite = link.text(&["emu", "kill"], QUICK);
        let leaving = polite.is_ok() && is_gone_within(ours.leader, FAREWELL);
        if !leaving {
            tracing::warn!(serial, "the emulator would not shut down, ending it");
            end(ours.leader);
        }
        Ok(())
    }

    pub fn shut_down_unwaited(&self, serial: &str) -> Result<(), DeviceError> {
        let link = self.link(serial)?;
        let is_gone = self.started().get(serial).map(Started::is_gone);
        if is_gone.ok_or_else(|| not_ours(serial))? {
            return Ok(());
        }
        link.unwaited(&["emu", "kill"])
    }

    pub fn has_started(&self, serial: &str) -> bool {
        self.started().contains_key(serial)
    }

    pub fn attach(&self, serial: &str) -> Result<AndroidDevice, DeviceError> {
        let mut link = self.link(serial)?;
        link.reads_fast = self.reads_fast;
        Ok(AndroidDevice::over(link))
    }

    pub fn attach_a_phone(&self, serial: &str) -> Result<AndroidDevice, DeviceError> {
        let mut link = Link::to_a_phone(&self.adb, serial)?;
        link.streams = self.reads_fast;
        Ok(AndroidDevice::over(link))
    }

    pub(crate) fn by_cable(&self, serial: &str) -> Result<AndroidByCable, DeviceError> {
        Link::to_a_phone(&self.adb, serial).map(AndroidByCable::over)
    }

    pub fn adb(&self) -> &Program {
        &self.adb
    }

    fn started(&self) -> MutexGuard<'_, HashMap<String, Started>> {
        self.started.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn link(&self, serial: &str) -> Result<Link, DeviceError> {
        Link::to(&self.adb, serial)
    }

    fn emulator(&self) -> Result<&Program, DeviceError> {
        self.emulator
            .as_ref()
            .ok_or_else(|| DeviceError::missing("emulator", EMULATOR_HINT))
    }
}

fn not_ours(serial: &str) -> DeviceError {
    DeviceError::Refused(format!("Usta did not start {serial} and leaves it running"))
}

pub fn is_emulator(serial: &str) -> bool {
    serial.strip_prefix(EMULATOR_PREFIX).is_some_and(|port| {
        (1..=LONGEST_PORT).contains(&port.len()) && port.bytes().all(|digit| digit.is_ascii_digit())
    })
}

fn sdk_roots() -> Vec<PathBuf> {
    let named = SDK_VARIABLES
        .into_iter()
        .filter_map(env::var_os)
        .filter(|root| !root.is_empty())
        .map(PathBuf::from);
    named.chain(at_home(USUAL_SDK)).collect()
}

fn at_home(folder: &str) -> Option<PathBuf> {
    env::var_os("HOME").map(|home| PathBuf::from(home).join(folder))
}

fn running_emulator(line: &str) -> Option<Running> {
    let mut words = line.split_whitespace();
    let serial = words.next()?;
    let state = words.next()?;
    is_emulator(serial).then(|| Running {
        serial: serial.to_owned(),
        state: state.to_owned(),
    })
}

fn is_avd_name(line: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-');
    !line.is_empty() && !line.starts_with('-') && line.chars().all(plain)
}
