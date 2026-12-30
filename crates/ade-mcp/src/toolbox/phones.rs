use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ade_devices::android::{Sdk, is_emulator};
use ade_devices::phones::{Lookout, Make, Phone, Roll, Way};
use ade_devices::{Device, DeviceError};

use super::listed::Listed;

const FRESH_FOR: Duration = Duration::from_secs(5);
const BOTH: [Make; 2] = [Make::Android, Make::Iphone];
const NOT_CHOSEN: &str = "The person has to choose it in Preview first.";
const CHOSEN: &str = "The person chose it. Start it with device_start and open the app of this \
                      project; installs, settings and other apps stay with the person.";
const NO_SCREEN_YET: &str =
    "The person runs the project on it with Run. Usta does not show its screen yet.";

type Seen = Arc<Mutex<Option<(Instant, Roll)>>>;

#[derive(Clone, Debug, Default)]
pub(super) struct Phones {
    lookout: Option<Lookout>,
    seen: Seen,
    chosen: Arc<Mutex<BTreeSet<String>>>,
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
    match (phone.stopped_by(), phone.make) {
        (Some(snag), _) => snag.told(),
        (None, Make::Android) => NOT_CHOSEN,
        (None, Make::Iphone) => NO_SCREEN_YET,
    }
}

fn listed(phone: &Phone, is_chosen: bool) -> Listed {
    let listed = match is_chosen && phone.make == Make::Android && phone.is_usable() {
        true => Listed::ready(phone.id(), format!("{} {CHOSEN}", over(phone))),
        false => Listed::missing(phone.id(), format!("{} {}", over(phone), told(phone))),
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

    pub(super) fn roll(&self) -> Roll {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, roll)) = seen.as_ref()
            && at.elapsed() < FRESH_FOR
        {
            return roll.clone();
        }
        let lookout = self.lookout.clone().unwrap_or_else(Lookout::locate);
        let roll = lookout.look(&BOTH);
        *seen = Some((Instant::now(), roll.clone()));
        roll
    }

    pub(super) fn list(&self) -> Vec<Listed> {
        let roll = self.roll();
        let chosen = self.chosen();
        roll.phones
            .iter()
            .map(|phone| listed(phone, chosen.contains(&phone.id())))
            .collect()
    }

    fn chosen(&self) -> MutexGuard<'_, BTreeSet<String>> {
        self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn lets_in(&self, id: &str) {
        self.chosen().insert(id.to_owned());
    }

    pub(super) fn shuts_out(&self, id: &str) {
        self.chosen().remove(id);
    }

    fn sdk(&self) -> Result<Sdk, DeviceError> {
        match self.lookout.as_ref().and_then(Lookout::sdk) {
            Some(sdk) => Ok(sdk.clone()),
            None => Sdk::locate(),
        }
    }

    fn is_known(&self, id: &str) -> bool {
        self.roll().find(id).is_some()
    }

    pub(super) fn android(
        &self,
        id: &str,
        serial: &str,
    ) -> Option<Result<Box<dyn Device>, DeviceError>> {
        if self.chosen().contains(id) {
            let device = self.sdk().and_then(|sdk| sdk.attach_a_phone(serial));
            return Some(device.map(|device| Box::new(device) as Box<dyn Device>));
        }
        let is_a_phone = !is_emulator(serial) && self.is_known(id);
        is_a_phone.then(|| Err(DeviceError::Refused(NOT_CHOSEN.to_owned())))
    }

    pub(super) fn iphone(&self, id: &str) -> Option<DeviceError> {
        self.is_known(id)
            .then(|| DeviceError::Refused(NO_SCREEN_YET.to_owned()))
    }
}
