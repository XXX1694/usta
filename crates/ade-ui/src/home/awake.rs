use ade_core::{LidGuard, LidHold};
use ade_words as say;

pub fn stays_awake(lid: LidHold) -> &'static str {
    match lid {
        LidHold::Rests => say::home::stays_awake(),
        LidHold::Holds => say::home::stays_awake_closed(),
        LidHold::HeldBack(LidGuard::Display) => say::home::lid_with_a_display(),
        LidHold::HeldBack(LidGuard::Power) => say::home::lid_on_battery(),
        LidHold::HeldBack(LidGuard::Heat) => say::home::lid_when_hot(),
        LidHold::Unread(_) => say::home::lid_unread(),
        LidHold::Refused => say::home::lid_refused(),
        LidHold::NotGivenBack => say::home::lid_not_given_back(),
    }
}
