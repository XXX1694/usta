use std::time::Duration;

use ade_board::{Kept, Limit, Patience, read};
use ade_devices::{Beats, DEMO_PHONE, DemoKind, DemoPhone, Device, DeviceError};

use super::machine::{Listed, Machine, Rules, WEB};

const ABOUT: &str = "the phone of the demo, with harbor_app on it";
const COMPANY: [(&str, DemoKind); 3] = [
    ("ios:harbor-17-pro", DemoKind::IPHONE),
    ("android:harbor-pixel", DemoKind::PIXEL),
    (WEB, DemoKind::PAGE),
];
const SAVED: [(&str, &str); 2] = [
    (
        "add-an-expense",
        include_str!("../../assets/add-an-expense.toml"),
    ),
    ("sign-in", include_str!("../../assets/sign-in.toml")),
];
const LIMIT: Limit = Limit {
    gigabytes: 28.2,
    cores: 14.0,
};
const PATIENCE: Patience = Patience {
    find: Duration::from_millis(900),
    check: Duration::from_millis(900),
    quiet: Duration::from_secs(8),
    pause: Duration::from_millis(1),
    still: None,
};

#[derive(Clone, Default)]
pub struct DemoMachine {
    beats: Beats,
    in_company: bool,
}

impl DemoMachine {
    pub fn keeping_time_with(beats: Beats) -> Self {
        Self {
            beats,
            in_company: false,
        }
    }

    pub fn with_company(beats: Beats) -> Self {
        Self {
            beats,
            in_company: true,
        }
    }

    pub fn saved() -> Vec<Kept> {
        SAVED
            .into_iter()
            .map(|(file, text)| Kept {
                file: file.to_owned(),
                scenario: read(file, text).map_err(|error| error.to_string()),
            })
            .collect()
    }
}

impl Machine for DemoMachine {
    fn list(&self) -> Vec<Listed> {
        if !self.in_company {
            return vec![Listed::ready(DEMO_PHONE, ABOUT).named(DemoKind::HARBOR.label)];
        }
        COMPANY
            .into_iter()
            .map(|(id, kind)| {
                let listed = Listed::ready(id, ABOUT).named(kind.label);
                if kind == DemoKind::IPHONE {
                    listed.already_on()
                } else {
                    listed
                }
            })
            .collect()
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        let device = device.trim();
        let kind = if self.in_company {
            let known = COMPANY.iter().find(|(id, _)| *id == device);
            known.map(|(_, kind)| *kind)
        } else {
            (device == DEMO_PHONE).then_some(DemoKind::HARBOR)
        };
        kind.map(|kind| Box::new(DemoPhone::of(kind, &self.beats)) as Box<dyn Device>)
            .ok_or_else(|| {
                DeviceError::Refused(format!(
                    "The demo has no device {device}, only {DEMO_PHONE}."
                ))
            })
    }

    fn rules(&self) -> Option<Rules> {
        self.in_company.then(|| Rules {
            limit: LIMIT,
            patience: PATIENCE,
            clock: self.beats.clock(),
        })
    }
}
