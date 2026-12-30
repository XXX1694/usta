use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::SessionId;
use ade_devices::{Before, Device, DeviceError};
use serde::{Deserialize, Serialize};

use crate::toolbox::cable::AtHand;
use crate::toolbox::machine::{Listed, Machine, Rules, WEB};

const FILE: &str = "owed.json";
const FRESH: &str = "owed.json.new";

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
    let name = device.lasting_name();
    if name.is_none() {
        tracing::warn!(
            platform,
            "a device says no name that lasts, nothing is noted for it"
        );
    }
    name.map(|name| format!("{platform}:{name}"))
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

    fn list_for(&self, whose: Option<SessionId>) -> Vec<Listed> {
        self.machine.list_for(whose)
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.start_for(None, device)
    }

    fn start_for(
        &self,
        whose: Option<SessionId>,
        device: &str,
    ) -> Result<Box<dyn Device>, DeviceError> {
        let mut started = self.machine.start_for(whose, device)?;
        self.ledger.settle(started.as_mut());
        Ok(started)
    }

    fn abandon(&self) {
        self.machine.abandon();
    }

    fn lets_in(&self, session: SessionId, phone: &str) {
        self.machine.lets_in(session, phone);
    }

    fn shuts_out(&self, session: SessionId, phone: &str) {
        self.machine.shuts_out(session, phone);
    }

    fn at_hand(&self, whose: SessionId, phone: Option<&str>) -> Result<AtHand, DeviceError> {
        self.machine.at_hand(whose, phone)
    }

    fn rules(&self) -> Option<Rules> {
        self.machine.rules()
    }
}

#[cfg(test)]
mod tests {
    use ade_devices::live::{Grip, Live, Source};
    use ade_devices::{Frame, Key, Node, Target};

    use super::*;

    struct Pixel {
        avd: &'static str,
        put_back: Vec<String>,
    }

    impl Pixel {
        fn called(avd: &'static str) -> Self {
            Self {
                avd,
                put_back: Vec::new(),
            }
        }
    }

    impl Device for Pixel {
        fn platform(&self) -> &'static str {
            "android"
        }

        fn label(&self) -> String {
            "emulator-5554".to_owned()
        }

        fn lasting_name(&self) -> Option<String> {
            Some(self.avd.to_owned())
        }

        fn live(&self) -> Option<Live> {
            let source = Source::best("A stream", Grip::default());
            Some(Live::open("Pixel 9 Pro", source, |_, _| Ok(())).0)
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

        fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
            self.put_back.push(before.was().to_owned());
            Ok(())
        }

        fn stop(&mut self) -> Result<(), DeviceError> {
            Ok(())
        }
    }

    #[test]
    fn a_debt_is_paid_to_its_own_emulator_and_not_to_one_of_the_same_type() -> std::io::Result<()> {
        let folder = tempfile::tempdir()?;
        let before = Before::new("theme", "", "no");
        Ledger::at(folder.path()).owes(&Pixel::called("Work"), &before);

        let after_a_crash = Ledger::at(folder.path());
        let mut private = Pixel::called("Private");
        after_a_crash.settle(&mut private);
        assert!(private.put_back.is_empty(), "{:?}", private.put_back);
        assert!(folder.path().join(FILE).exists(), "the debt was struck");

        let mut work = Pixel::called("Work");
        after_a_crash.settle(&mut work);
        assert_eq!(work.put_back, ["no"]);
        assert!(!folder.path().join(FILE).exists());
        Ok(())
    }
}
