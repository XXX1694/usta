use std::time::Duration;

use crate::device::Key;
use crate::error::DeviceError;
use crate::live::{Area, Handed, Live};

pub(crate) struct ByHand<'a> {
    pub(crate) live: Option<&'a Live>,
    pub(crate) pressed: Duration,
}

impl ByHand<'_> {
    fn is_done(
        &self,
        act: impl FnOnce(&Live) -> Result<Handed, DeviceError>,
    ) -> Result<bool, DeviceError> {
        let handed = self.live.map_or(Ok(Handed::NotNow), act)?;
        Ok(handed == Handed::Done)
    }

    pub(crate) fn taps(&self, area: Option<Area>) -> Result<bool, DeviceError> {
        let Some(area) = area else { return Ok(false) };
        self.is_done(|live| live.tap_for_usta(area.center(), self.pressed))
    }

    pub(crate) fn taps_a_field(&self, area: Option<Area>) -> Result<bool, DeviceError> {
        let Some(area) = area else { return Ok(false) };
        self.is_done(|live| live.tap_a_field_for_usta(area, self.pressed))
    }

    pub(crate) fn types(&self, text: &str) -> Result<bool, DeviceError> {
        self.is_done(|live| live.type_for_usta(text))
    }

    pub(crate) fn presses(&self, key: Key) -> Result<bool, DeviceError> {
        self.is_done(|live| live.key_for_usta(key))
    }

    pub(crate) fn swipes(&self, from: Option<Area>, to: Option<Area>) -> Result<bool, DeviceError> {
        let Some((from, to)) = from.zip(to) else {
            return Ok(false);
        };
        self.is_done(|live| live.swipe_for_usta(from.center(), to.center()))
    }
}
