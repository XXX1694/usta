#[cfg(target_os = "macos")]
mod clipboard;
mod device;
mod devices;
mod hollow;
mod input;
#[cfg(target_os = "macos")]
mod keyboard;
#[cfg(target_os = "macos")]
mod live;
mod panel;
mod probe;
mod settings;
mod shape;
mod tidy;
mod ui;
mod web_page;

use std::env;
use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::error::DeviceError;
use crate::program::{Program, find_program};

pub use device::IosDevice;
pub use devices::{Simulator, parse_devices};
pub use ui::parse_ui;

#[cfg(target_os = "macos")]
use devices::power_of;

const PICTURE: Duration = Duration::from_secs(8);
const QUICK: Duration = Duration::from_secs(15);
const SLOW: Duration = Duration::from_secs(30);
const LONGEST_BOOT: Duration = Duration::from_secs(3600);
const XCRUN_HINT: &str = "xcode-select --install";
pub const AXE_HINT: &str = "brew install cameroncooke/axe/axe";
pub const SCREEN_FLAG: &str = "--simulator-screen";

pub fn serve_screen(udid: &str, port: &str) -> Result<(), DeviceError> {
    #[cfg(target_os = "macos")]
    return live::serve(udid, port).map_err(DeviceError::Refused);
    #[cfg(not(target_os = "macos"))]
    return Err(DeviceError::Refused(format!(
        "no simulator {udid} for {port}: simulators run on a Mac only"
    )));
}

#[derive(Clone, Debug)]
pub struct Simctl {
    simctl: Program,
    axe: Option<Program>,
    screen: Option<Program>,
}

impl Simctl {
    pub fn locate() -> Result<Simctl, DeviceError> {
        let xcrun =
            find_program("xcrun", &[]).ok_or_else(|| DeviceError::missing("xcrun", XCRUN_HINT))?;
        let axe = find_program("axe", &[]).map(Program::at);
        let found = Simctl::with(Program::at(xcrun).with(&["simctl"]), axe);
        let usta = Program::at(env::current_exe()?).with(&[SCREEN_FLAG]);
        Ok(found.screened_by(usta))
    }

    pub fn with(simctl: Program, axe: Option<Program>) -> Simctl {
        Simctl {
            simctl,
            axe,
            screen: None,
        }
    }

    pub fn screened_by(mut self, helper: Program) -> Simctl {
        self.screen = Some(helper);
        self
    }

    pub fn has_axe(&self) -> bool {
        self.axe.is_some()
    }

    pub fn simulators(&self) -> Result<Vec<Simulator>, DeviceError> {
        parse_devices(&self.simctl.text(&["list", "devices", "--json"], QUICK)?)
    }

    pub fn boot(&self, udid: &str, patience: Duration) -> Result<(), DeviceError> {
        let patience = patience.min(LONGEST_BOOT);
        let begun = Instant::now();
        settled(self.simctl.text(&["boot", udid], patience), "booted")?;
        let left = patience.saturating_sub(begun.elapsed());
        self.simctl
            .text(&["bootstatus", udid, "-b"], left)
            .map(drop)
    }

    pub fn shut_down(&self, udid: &str) -> Result<(), DeviceError> {
        settled(self.simctl.text(&["shutdown", udid], SLOW), "shutdown")
    }

    pub fn shut_down_unwaited(&self, udid: &str) -> Result<(), DeviceError> {
        self.simctl
            .command(&["shutdown", udid])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn device(&self, udid: &str, clipboard: clipboard::Clipboard) -> IosDevice {
        IosDevice::over(self.clone(), udid.to_owned()).sharing(clipboard)
    }

    pub fn attach(&self, udid: &str) -> Result<IosDevice, DeviceError> {
        let known = self
            .simulators()?
            .into_iter()
            .find(|simulator| simulator.udid.eq_ignore_ascii_case(udid.trim()))
            .ok_or_else(|| DeviceError::Refused(format!("there is no simulator {udid}")))?;
        Ok(IosDevice::over(self.clone(), known.udid))
    }
}

fn settled(answer: Result<String, DeviceError>, state: &str) -> Result<(), DeviceError> {
    match answer {
        Err(DeviceError::Failed { detail, .. }) if is_already(&detail, state) => Ok(()),
        other => other.map(drop),
    }
}

fn is_already(detail: &str, state: &str) -> bool {
    let detail = detail.to_ascii_lowercase();
    detail.contains(&format!("current state: {state}"))
        || detail.contains(&format!("already {state}"))
}
