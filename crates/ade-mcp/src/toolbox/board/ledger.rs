use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_devices::{Before, Device, DeviceError};
use serde::{Deserialize, Serialize};

use crate::toolbox::machine::{Listed, Machine, Rules, WEB};

const FILE: &str = "owed.json";
const FRESH: &str = "owed.json.new";
const IOS: &str = "ios";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Debt {
    device: String,
    setting: String,
    app: String,
    was: String,
}

#[derive(Default)]
struct Owed {
    inherited: Vec<Debt>,
    own: Vec<Debt>,
}

pub(crate) struct Ledger {
    folder: PathBuf,
    owed: Mutex<Owed>,
}

fn name_of(device: &dyn Device) -> Option<String> {
    let platform = device.platform();
    if platform == WEB {
        return None;
    }
    let model = if platform == IOS {
        String::new()
    } else {
        device
            .live()
            .map(|live| live.model().to_owned())
            .unwrap_or_default()
    };
    let name = if model.is_empty() {
        device.label()
    } else {
        model
    };
    Some(format!("{platform}:{name}"))
}

impl Ledger {
    pub(crate) fn at(folder: &Path) -> Arc<Self> {
        let inherited = fs::read(folder.join(FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Arc::new(Self {
            folder: folder.to_path_buf(),
            owed: Mutex::new(Owed {
                inherited,
                own: Vec::new(),
            }),
        })
    }

    fn owed(&self) -> MutexGuard<'_, Owed> {
        self.owed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self, owed: &Owed) {
        let debts: Vec<&Debt> = owed.inherited.iter().chain(&owed.own).collect();
        let written = if debts.is_empty() {
            fs::remove_file(self.folder.join(FILE))
        } else {
            let text = serde_json::to_vec_pretty(&debts).unwrap_or_default();
            fs::create_dir_all(&self.folder)
                .and_then(|()| fs::write(self.folder.join(FRESH), text))
                .and_then(|()| fs::rename(self.folder.join(FRESH), self.folder.join(FILE)))
        };
        if let Err(error) = written {
            tracing::warn!(%error, "what a device is owed was not written down");
        }
    }

    pub(super) fn owes(&self, device: &dyn Device, before: &Before) {
        let Some(device) = name_of(device) else {
            return;
        };
        let mut owed = self.owed();
        owed.own.push(Debt {
            device,
            setting: before.setting.to_owned(),
            app: before.app().to_owned(),
            was: before.was().to_owned(),
        });
        self.write(&owed);
    }

    pub(super) fn paid(&self, device: &dyn Device, before: &Before) {
        let Some(device) = name_of(device) else {
            return;
        };
        let mut owed = self.owed();
        let of = |debt: &Debt| debt.device == device && debt.setting == before.setting;
        if let Some(at) = owed.own.iter().rposition(of) {
            owed.own.remove(at);
            self.write(&owed);
        }
    }

    fn settle(&self, device: &mut dyn Device) {
        if self.owed().inherited.is_empty() {
            return;
        }
        let Some(name) = name_of(device) else { return };
        let mine: Vec<Debt> = {
            let mut owed = self.owed();
            let (mine, others) = owed
                .inherited
                .drain(..)
                .partition(|debt| debt.device == name);
            owed.inherited = others;
            mine
        };
        let mut unpaid = Vec::new();
        for debt in mine.into_iter().rev() {
            let Some(before) = Before::known(&debt.setting, &debt.app, &debt.was) else {
                continue;
            };
            match device.put_back(&before) {
                Ok(()) => tracing::info!(setting = debt.setting, "a setting was put back late"),
                Err(error) => {
                    tracing::warn!(%error, setting = debt.setting, "a setting stays changed");
                    unpaid.insert(0, debt);
                }
            }
        }
        let mut owed = self.owed();
        owed.inherited.extend(unpaid);
        self.write(&owed);
    }
}

pub(crate) struct Honest {
    machine: Arc<dyn Machine>,
    ledger: Arc<Ledger>,
}

impl Honest {
    pub(crate) fn over(machine: Arc<dyn Machine>, ledger: Arc<Ledger>) -> Arc<dyn Machine> {
        Arc::new(Self { machine, ledger })
    }
}

impl Machine for Honest {
    fn list(&self) -> Vec<Listed> {
        self.machine.list()
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        let mut started = self.machine.start(device)?;
        self.ledger.settle(started.as_mut());
        Ok(started)
    }

    fn abandon(&self) {
        self.machine.abandon();
    }

    fn rules(&self) -> Option<Rules> {
        self.machine.rules()
    }
}
