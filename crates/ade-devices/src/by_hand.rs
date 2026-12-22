use std::time::Duration;

use crate::device::Key;
use crate::error::DeviceError;
use crate::live::{Area, Handed, Live, Place};

const MIDDLE: f32 = 0.5;
const FAR_ENOUGH: f32 = 0.7;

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

    pub(crate) fn can_type(&self) -> bool {
        self.live.is_some_and(Live::types_for_usta_now)
    }

    pub(crate) fn types(&self, text: &str) -> Result<bool, DeviceError> {
        self.is_done(|live| live.type_for_usta(text))
    }

    pub(crate) fn presses(&self, key: Key) -> Result<bool, DeviceError> {
        self.is_done(|live| live.key_for_usta(key))
    }

    pub(crate) fn goes_back(&self) -> Result<bool, DeviceError> {
        let (edge, middle) = (Place::new(0., MIDDLE), Place::new(FAR_ENOUGH, MIDDLE));
        self.is_done(|live| live.swipe_for_usta(edge, middle))
    }

    pub(crate) fn swipes(&self, from: Option<Area>, to: Option<Area>) -> Result<bool, DeviceError> {
        let Some((from, to)) = from.zip(to) else {
            return Ok(false);
        };
        self.is_done(|live| live.swipe_for_usta(from.center(), to.center()))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::live::{Act, Feed, Grip, Source, State};

    type Heard = Arc<Mutex<Vec<f32>>>;

    fn held(fingers: u8) -> (Live, Feed, Heard) {
        let heard = Heard::default();
        let noting = Arc::clone(&heard);
        let grip = Grip {
            fingers,
            ..Grip::default()
        };
        let (live, feed) = Live::open("", Source::best("fake", grip), move |act, _| {
            if let Act::Touch(touch) = act
                && let Ok(mut heard) = noting.lock()
            {
                heard.push(touch.first.x);
            }
            Ok(())
        });
        feed.say(State::Live);
        (live, feed, heard)
    }

    fn goes_back(live: &Live) -> bool {
        let hand = ByHand {
            live: Some(live),
            pressed: Duration::from_millis(1),
        };
        let _watched = live.attend();
        hand.goes_back().is_ok_and(|done| done)
    }

    #[test]
    fn going_back_is_a_swipe_from_the_left_edge_and_needs_a_hand() {
        let (live, _feed, heard) = held(1);
        assert!(goes_back(&live));
        let places = heard.lock().map(|heard| heard.clone()).unwrap_or_default();
        assert_eq!(places.first(), Some(&0.));
        assert_eq!(places.last(), Some(&FAR_ENOUGH));
        assert!(places.is_sorted());
        let (handless, _feed, _) = held(0);
        assert!(!goes_back(&handless));
    }
}
