mod boot;
mod device;
mod dump;
mod input;
mod link;

use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::error::DeviceError;
use crate::loans::{Loans, kill_group};
use crate::program::{Program, find_program};

pub use device::AndroidDevice;
pub use dump::parse_dump;

use link::Link;

const QUICK: Duration = Duration::from_secs(15);
const SLOW: Duration = Duration::from_secs(30);
const ADB_HINT: &str = "brew install --cask android-platform-tools";
const EMULATOR_HINT: &str = "install the Android Emulator from Android Studio's SDK Manager";
const SDK_VARIABLES: [&str; 2] = ["ANDROID_HOME", "ANDROID_SDK_ROOT"];
const USUAL_SDK: &str = "Library/Android/sdk";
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
    started: Arc<Mutex<HashMap<String, u32>>>,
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
        Ok(Sdk::with(Program::at(adb), emulator.map(Program::at)))
    }

    pub fn with(adb: Program, emulator: Option<Program>) -> Sdk {
        Sdk {
            adb,
            emulator,
            loans: Loans::default(),
            started: Arc::default(),
        }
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
        let polite = self.link(serial)?.text(&["emu", "kill"], QUICK).map(drop);
        let leader = self.started().remove(serial);
        match (polite, leader) {
            (Err(refused), Some(leader)) => {
                tracing::warn!(%refused, serial, "the emulator would not shut down, ending it");
                kill_group(leader);
                Ok(())
            }
            (outcome, _) => outcome,
        }
    }

    pub fn shut_down_unwaited(&self, serial: &str) -> Result<(), DeviceError> {
        self.link(serial)?.unwaited(&["emu", "kill"])
    }

    pub fn attach(&self, serial: &str) -> Result<AndroidDevice, DeviceError> {
        self.link(serial).map(AndroidDevice::over)
    }

    fn started(&self) -> MutexGuard<'_, HashMap<String, u32>> {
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
    let usual = env::var_os("HOME").map(|home| PathBuf::from(home).join(USUAL_SDK));
    named.chain(usual).collect()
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
