use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LidGuard {
    Power,
    Heat,
}

pub const LID_GUARDS: [LidGuard; 2] = [LidGuard::Power, LidGuard::Heat];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MacNow {
    pub is_plugged: bool,
    pub is_hot: bool,
}

impl LidGuard {
    pub fn lets_through(self, mac: MacNow) -> bool {
        match self {
            LidGuard::Power => mac.is_plugged,
            LidGuard::Heat => !mac.is_hot,
        }
    }

    pub fn holds_back(mac: MacNow) -> Option<Self> {
        LID_GUARDS
            .into_iter()
            .find(|guard| !guard.lets_through(mac))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "lid", content = "by", rename_all = "snake_case")]
pub enum LidHold {
    #[default]
    Rests,
    Holds,
    HeldBack(LidGuard),
    Refused,
}

#[cfg(test)]
mod tests {
    use super::*;

    const COOL_AT_THE_WALL: MacNow = MacNow {
        is_plugged: true,
        is_hot: false,
    };

    #[test]
    fn a_plugged_cool_mac_passes_every_guard_and_each_guard_stops_its_own_case() {
        assert_eq!(LidGuard::holds_back(COOL_AT_THE_WALL), None);
        let on_battery = MacNow {
            is_plugged: false,
            ..COOL_AT_THE_WALL
        };
        assert_eq!(LidGuard::holds_back(on_battery), Some(LidGuard::Power));
        let hot = MacNow {
            is_hot: true,
            ..COOL_AT_THE_WALL
        };
        assert_eq!(LidGuard::holds_back(hot), Some(LidGuard::Heat));
        for guard in LID_GUARDS {
            let stopped = [on_battery, hot].map(|mac| !guard.lets_through(mac));
            assert_eq!(stopped.iter().filter(|it| **it).count(), 1, "{guard:?}");
        }
    }

    #[test]
    fn what_the_host_does_with_the_lid_travels_and_an_old_host_says_it_rests() {
        let told = serde_json::to_string(&LidHold::HeldBack(LidGuard::Heat)).unwrap();
        assert_eq!(told, r#"{"lid":"held_back","by":"heat"}"#);
        assert_eq!(
            serde_json::from_str::<LidHold>(&told).unwrap(),
            LidHold::HeldBack(LidGuard::Heat)
        );
        assert_eq!(LidHold::default(), LidHold::Rests);
    }
}
