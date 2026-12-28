use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LidGuard {
    Display,
    Power,
    Heat,
}

pub const LID_GUARDS: [LidGuard; 3] = [LidGuard::Display, LidGuard::Power, LidGuard::Heat];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacNow {
    pub has_another_display: Option<bool>,
    pub is_plugged: Option<bool>,
    pub is_hot: Option<bool>,
}

impl LidGuard {
    pub fn lets_through(self, mac: MacNow) -> Option<bool> {
        match self {
            LidGuard::Display => mac.has_another_display.map(|it| !it),
            LidGuard::Power => mac.is_plugged,
            LidGuard::Heat => mac.is_hot.map(|it| !it),
        }
    }

    pub fn holds_back(mac: MacNow) -> Option<LidHold> {
        LID_GUARDS
            .into_iter()
            .find_map(|guard| match guard.lets_through(mac) {
                Some(true) => None,
                Some(false) => Some(LidHold::HeldBack(guard)),
                None => Some(LidHold::Unread(guard)),
            })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "lid", content = "by", rename_all = "snake_case")]
pub enum LidHold {
    #[default]
    Rests,
    Holds,
    HeldBack(LidGuard),
    Unread(LidGuard),
    Refused,
    NotGivenBack,
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALONE_COOL_AT_THE_WALL: MacNow = MacNow {
        has_another_display: Some(false),
        is_plugged: Some(true),
        is_hot: Some(false),
    };

    fn with(change: impl FnOnce(&mut MacNow)) -> MacNow {
        let mut mac = ALONE_COOL_AT_THE_WALL;
        change(&mut mac);
        mac
    }

    #[test]
    fn only_a_mac_alone_at_the_wall_and_cool_passes_and_each_guard_stops_its_own_case() {
        assert_eq!(LidGuard::holds_back(ALONE_COOL_AT_THE_WALL), None);
        let stopped = [
            (
                with(|mac| mac.has_another_display = Some(true)),
                LidGuard::Display,
            ),
            (with(|mac| mac.is_plugged = Some(false)), LidGuard::Power),
            (with(|mac| mac.is_hot = Some(true)), LidGuard::Heat),
        ];
        for (mac, by) in stopped {
            assert_eq!(LidGuard::holds_back(mac), Some(LidHold::HeldBack(by)));
            for guard in LID_GUARDS {
                assert_eq!(guard.lets_through(mac), Some(guard != by), "{guard:?}");
            }
        }
    }

    #[test]
    fn what_cannot_be_read_holds_the_lid_back_and_says_which() {
        let unread = [
            (
                with(|mac| mac.has_another_display = None),
                LidGuard::Display,
            ),
            (with(|mac| mac.is_plugged = None), LidGuard::Power),
            (with(|mac| mac.is_hot = None), LidGuard::Heat),
        ];
        for (mac, by) in unread {
            assert_eq!(by.lets_through(mac), None);
            assert_eq!(LidGuard::holds_back(mac), Some(LidHold::Unread(by)));
        }
    }

    #[test]
    fn what_the_host_does_with_the_lid_travels_and_an_old_host_says_it_rests() {
        let told = serde_json::to_string(&LidHold::HeldBack(LidGuard::Heat)).unwrap();
        assert_eq!(told, r#"{"lid":"held_back","by":"heat"}"#);
        let heard: LidHold = serde_json::from_str(&told).unwrap();
        assert_eq!(heard, LidHold::HeldBack(LidGuard::Heat));
        let plain = serde_json::to_string(&LidHold::NotGivenBack).unwrap();
        assert_eq!(plain, r#"{"lid":"not_given_back"}"#);
        assert_eq!(LidHold::default(), LidHold::Rests);
    }
}
