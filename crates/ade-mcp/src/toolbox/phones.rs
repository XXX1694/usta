use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::SessionId;
use ade_devices::android::{Sdk, is_emulator};
use ade_devices::phones::{Lookout, Make, Phone, Snag, Way};
use ade_devices::{ByCable, Device, DeviceError};

use super::cable::AtHand;
use super::listed::Listed;

const FRESH_FOR: Duration = Duration::from_secs(5);
const NOT_CHOSEN: &str = "The person has to choose it in Preview first.";
const CHOSEN: &str = "The person chose it. Start it with device_start and open the app of this \
                      project; other apps stay with the person.";
const CHOSEN_IPHONE: &str = "The person chose it. Its screen stands in Preview for the person \
                             alone, so it cannot be started, read or touched: use device_run, \
                             device_install, device_logs, device_link, device_get, device_put \
                             and device_app.";
const NONE_CHOSEN: &str = "The person has not chosen a phone. Ask them to choose it in Preview \
                           first.";
const SEVERAL: &str = "The person chose several phones. Pass device with the id from list_devices.";
const NO_PHONE: &str = "This tool is for a phone. On an emulator use adb -s emulator-<port> from \
                        the shell, on a simulator xcrun simctl.";

type Seen = HashMap<Make, (Instant, Vec<Phone>)>;

#[derive(Clone, Debug, Default)]
pub(super) struct Phones {
    lookout: Option<Lookout>,
    seen: Arc<Mutex<Seen>>,
    chosen: Arc<Mutex<BTreeSet<(String, SessionId)>>>,
}

fn over(phone: &Phone) -> String {
    let name = match phone.system.is_empty() {
        true => phone.name.clone(),
        false => format!("{} ({})", phone.name, phone.system),
    };
    match phone.way {
        Way::Cable => format!("{name}, a phone over the cable."),
        Way::Wifi => format!("{name}, a phone over Wi-Fi."),
        Way::Away => format!("{name}, a phone that was here before."),
    }
}

fn told(phone: &Phone) -> &'static str {
    phone.stopped_by().map_or(NOT_CHOSEN, Snag::told)
}

fn listed(phone: &Phone, is_chosen: bool) -> Listed {
    let is_open = is_chosen && phone.is_usable();
    let listed = match (is_open, phone.make) {
        (true, Make::Android) => Listed::ready(phone.id(), format!("{} {CHOSEN}", over(phone))),
        (true, Make::Iphone) => {
            Listed::missing(phone.id(), format!("{} {CHOSEN_IPHONE}", over(phone)))
        }
        (false, _) => Listed::missing(phone.id(), format!("{} {}", over(phone), told(phone))),
    };
    listed.named(phone.name.clone())
}

impl Phones {
    pub(super) fn seen_by(lookout: Lookout) -> Self {
        Self {
            lookout: Some(lookout),
            ..Self::default()
        }
    }

    fn lookout(&self) -> Lookout {
        self.lookout.clone().unwrap_or_else(Lookout::locate)
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn of(&self, make: Make) -> Vec<Phone> {
        let known = self.seen().get(&make).cloned();
        if let Some((_, phones)) = known.filter(|(at, _)| at.elapsed() < FRESH_FOR) {
            return phones;
        }
        self.looks(make)
    }

    fn looks(&self, make: Make) -> Vec<Phone> {
        let phones = self.lookout().look(&[make]).phones;
        self.seen().insert(make, (Instant::now(), phones.clone()));
        phones
    }

    pub(super) fn list(&self, whose: Option<SessionId>) -> Vec<Listed> {
        let (androids, iphones) = thread::scope(|scope| {
            let iphones = scope.spawn(|| self.of(Make::Iphone));
            (self.of(Make::Android), iphones.join().unwrap_or_default())
        });
        androids
            .iter()
            .chain(&iphones)
            .map(|phone| listed(phone, self.is_chosen(whose, &phone.id())))
            .collect()
    }

    fn chosen(&self) -> MutexGuard<'_, BTreeSet<(String, SessionId)>> {
        self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_chosen(&self, whose: Option<SessionId>, id: &str) -> bool {
        let is_whose = |session| whose.is_none_or(|whose| whose == session);
        let chosen = self.chosen();
        chosen
            .iter()
            .any(|(phone, session)| phone == id && is_whose(*session))
    }

    pub(super) fn lets_in(&self, session: SessionId, id: &str) {
        self.chosen().insert((id.to_owned(), session));
    }

    pub(super) fn shuts_out(&self, session: SessionId, id: &str) {
        self.chosen().remove(&(id.to_owned(), session));
    }

    fn sdk(&self) -> Result<Sdk, DeviceError> {
        match self.lookout.as_ref().and_then(Lookout::sdk) {
            Some(sdk) => Ok(sdk.clone()),
            None => Sdk::locate(),
        }
    }

    fn is_known(&self, make: Make, id: &str) -> bool {
        self.of(make).iter().any(|phone| phone.id() == id)
    }

    pub(super) fn android(
        &self,
        whose: Option<SessionId>,
        id: &str,
        serial: &str,
    ) -> Option<Result<Box<dyn Device>, DeviceError>> {
        if self.is_chosen(whose, id) {
            let device = self.sdk().and_then(|sdk| sdk.attach_a_phone(serial));
            return Some(device.map(|device| Box::new(device) as Box<dyn Device>));
        }
        let is_a_phone = !is_emulator(serial) && self.is_known(Make::Android, id);
        is_a_phone.then(|| Err(DeviceError::Refused(NOT_CHOSEN.to_owned())))
    }

    fn chosen_by(&self, whose: SessionId, wanted: Option<&str>) -> Result<String, &'static str> {
        let is_one = |id: &str| {
            let family = id.split(':').next();
            wanted.is_none_or(|wanted| id.eq_ignore_ascii_case(wanted) || family == Some(wanted))
        };
        let chosen = self.chosen();
        let mut open = chosen
            .iter()
            .filter(|(id, session)| *session == whose && is_one(id))
            .map(|(id, _)| id.clone());
        match (open.next(), open.next()) {
            (Some(one), None) => Ok(one),
            (Some(_), Some(_)) => Err(SEVERAL),
            (None, _) => Err(match wanted.and_then(|id| id.split_once(':')) {
                Some((_, serial)) if is_emulator(serial) => NO_PHONE,
                Some(_) => NOT_CHOSEN,
                None => NONE_CHOSEN,
            }),
        }
    }

    pub(super) fn at_hand(
        &self,
        whose: SessionId,
        wanted: Option<&str>,
    ) -> Result<AtHand, DeviceError> {
        let refused = |why: &str| DeviceError::Refused(why.to_owned());
        let id = self.chosen_by(whose, wanted).map_err(refused)?;
        let (family, serial) = id.split_once(':').ok_or_else(|| refused(NO_PHONE))?;
        let make = match family == Make::Android.family() {
            true => Make::Android,
            false => Make::Iphone,
        };
        let cable = ByCable::to(&self.lookout(), make, serial)?;
        let name = {
            let seen = self.seen();
            let phones = seen.get(&make).map(|(_, phones)| phones.iter());
            let phone = phones.and_then(|mut phones| phones.find(|phone| phone.id() == id));
            phone.map_or_else(|| serial.to_owned(), |phone| phone.name.clone())
        };
        Ok(AtHand { id, name, cable })
    }

    pub(super) fn iphone(
        &self,
        whose: Option<SessionId>,
        id: &str,
    ) -> Option<Result<Box<dyn Device>, DeviceError>> {
        if !self.is_chosen(whose, id) {
            return None;
        }
        let phones = self.looks(Make::Iphone);
        let phone = phones.iter().find(|phone| phone.id() == id);
        let missing = || DeviceError::Refused(Snag::Away.told().to_owned());
        let screen = phone
            .ok_or_else(missing)
            .and_then(|phone| self.lookout().screen_of(phone));
        Some(screen.map(|screen| Box::new(screen) as Box<dyn Device>))
    }

    pub(super) fn why_no_iphone(&self, id: &str) -> Option<DeviceError> {
        self.is_known(Make::Iphone, id)
            .then(|| DeviceError::Refused(NOT_CHOSEN.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    use ade_devices::Program;

    use super::*;

    const WAITS_FOR_THE_OTHER: &str = r#"#!/bin/sh
here="$(dirname "$0")"
touch "$here/$(basename "$0").came"
left=100
while [ ! -f "$here/OTHER.came" ] && [ "$left" -gt 0 ]; do sleep 0.05; left=$((left - 1)); done
[ -f "$here/OTHER.came" ] || touch "$here/alone"
"#;

    fn program(folder: &Path, name: &str, waits_for: &str) -> Program {
        let path = folder.join(name);
        std::fs::write(&path, WAITS_FOR_THE_OTHER.replace("OTHER", waits_for)).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        Program::at(path)
    }

    fn phones(folder: &Path) -> Phones {
        let sdk = Sdk::with(program(folder, "adb", "xcrun"), None);
        Phones::seen_by(Lookout::with(
            Some(sdk),
            Some(program(folder, "xcrun", "adb")),
        ))
    }

    #[test]
    fn both_kinds_are_looked_for_at_the_same_time() {
        let folder = tempfile::tempdir().unwrap();
        assert!(phones(folder.path()).list(None).is_empty());
        for came in ["adb.came", "xcrun.came"] {
            assert!(folder.path().join(came).exists(), "{came}");
        }
        assert!(!folder.path().join("alone").exists());
    }

    #[test]
    fn an_emulator_never_waits_for_the_iphones() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("xcrun.came"), "").unwrap();
        let phones = phones(folder.path());
        assert!(phones.android(None, "android:Pixel_9", "Pixel_9").is_none());
        assert!(phones.seen().contains_key(&Make::Android));
        assert!(!phones.seen().contains_key(&Make::Iphone));
    }
}
