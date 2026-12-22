use super::hand::{Act, Phase, Touch};
use super::hold::Hold;
use crate::error::DeviceError;

const TAKEN: &str = "the person has a finger on the screen";

pub(super) fn is_the_persons(error: &DeviceError) -> bool {
    matches!(error, DeviceError::Refused(why) if why == TAKEN)
}

pub(super) struct Whose {
    hold: Hold,
    ustas: Option<Touch>,
    is_the_persons_down: bool,
}

impl Whose {
    pub(super) fn by(hold: Hold) -> Self {
        Self {
            hold,
            ustas: None,
            is_the_persons_down: false,
        }
    }

    pub(super) fn may_usta(&self, act: &Act) -> Result<(), DeviceError> {
        let Act::Touch(touch) = act else {
            return Ok(());
        };
        let may = match touch.phase {
            Phase::Down => !(self.is_the_persons_down && self.hold.is_held()),
            Phase::Move | Phase::Up | Phase::Cancel => self.ustas.is_some(),
        };
        may.then_some(())
            .ok_or_else(|| DeviceError::Refused(TAKEN.to_owned()))
    }

    pub(super) fn usta_did(&mut self, act: &Act) {
        if let Act::Touch(touch) = act {
            let is_down = matches!(touch.phase, Phase::Down | Phase::Move);
            self.ustas = is_down.then_some(*touch);
        }
    }

    pub(super) fn makes_way_for(&mut self, act: &Act) -> Option<Act> {
        let Act::Touch(touch) = act else {
            return None;
        };
        match touch.phase {
            Phase::Down => self.is_the_persons_down = true,
            Phase::Up | Phase::Cancel => self.is_the_persons_down = false,
            Phase::Move => {}
        }
        let given_up = self.ustas.take_if(|_| touch.phase == Phase::Down)?;
        Some(Act::Touch(Touch {
            phase: Phase::Cancel,
            ..given_up
        }))
    }
}
