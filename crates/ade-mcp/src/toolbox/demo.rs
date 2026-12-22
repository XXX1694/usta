use ade_devices::{Beats, DEMO_PHONE, DemoPhone, Device, DeviceError};

use super::machine::{Listed, Machine};

const ABOUT: &str = "the phone of the demo, with harbor_app on it";

#[derive(Clone, Default)]
pub struct DemoMachine {
    beats: Beats,
}

impl DemoMachine {
    pub fn keeping_time_with(beats: Beats) -> Self {
        Self { beats }
    }
}

impl Machine for DemoMachine {
    fn list(&self) -> Vec<Listed> {
        vec![Listed::ready(DEMO_PHONE, ABOUT)]
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        if device.trim() == DEMO_PHONE {
            return Ok(Box::new(DemoPhone::keeping_time_with(&self.beats)));
        }
        Err(DeviceError::Refused(format!(
            "The demo has no device {device}, only {DEMO_PHONE}."
        )))
    }
}
