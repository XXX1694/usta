use std::sync::Arc;

use ade_core::Program;

use super::axe::AxeHand;
use super::fault::Fault;
use super::link::{Helper, Wanted};
use super::own::Layout;
use super::shots::Shots;
use super::stream::Stream;
use super::way::{Backstage, End, Power, Running, Stage, Way};
use crate::error::DeviceError;
use crate::ios::clipboard::Clipboard;
use crate::ios::{IosDevice, QUICK, Simctl, keyboard, power_of};
use crate::live::{Button, Grip, Pace};

pub(super) struct Simulated {
    pub simctl: Simctl,
    pub udid: String,
    pub clipboard: Clipboard,
    pub turns_over: bool,
}

impl Simulated {
    fn camera(&self) -> IosDevice {
        self.simctl.device(&self.udid, self.clipboard.clone())
    }

    fn own(&self, program: &Program, pace: Pace, stage: Stage) -> Result<Box<dyn Running>, Fault> {
        let udid = self.udid.clone();
        let has_latin_keys: Layout = Arc::new(move || keyboard::is_latin(&udid));
        let wanted = Wanted {
            program,
            udid: &self.udid,
            clipboard: self.clipboard.clone(),
            has_latin_keys,
            turns_over: self.turns_over,
        };
        Ok(Box::new(Helper::start(wanted, pace, stage)?))
    }

    fn axe_hand(&self, stage: &Stage) -> Option<AxeHand> {
        let axe = self.simctl.axe.clone()?;
        Some(AxeHand::over(
            axe,
            &self.udid,
            self.camera(),
            stage.turns.clone(),
        ))
    }
}

fn own_grip() -> Grip {
    Grip {
        fingers: 2,
        types: true,
        turns: true,
        buttons: vec![Button::Home, Button::Lock],
        ..Grip::default()
    }
}

fn axe_grip() -> Grip {
    Grip {
        fingers: 1,
        ..own_grip()
    }
}

impl Backstage for Simulated {
    fn ways(&self) -> Vec<(Way, Grip)> {
        let mut ways = Vec::new();
        if self.simctl.screen.is_some() {
            ways.push((Way::Own, own_grip()));
        }
        let by_axe = match &self.simctl.axe {
            Some(_) => axe_grip(),
            None => Grip::default(),
        };
        if self.simctl.axe.is_some() {
            ways.push((Way::Stream, by_axe.clone()));
        }
        ways.push((Way::Shots, by_axe));
        ways
    }

    fn start(&mut self, way: Way, pace: Pace, stage: Stage) -> Result<Box<dyn Running>, End> {
        match (way, &self.simctl.screen, &self.simctl.axe) {
            (Way::Own, Some(program), _) => self
                .own(program, pace, stage)
                .map_err(|fault| End::Broke(fault.to_string())),
            (Way::Stream, _, Some(axe)) => {
                let Some(hand) = self.axe_hand(&stage) else {
                    return Err(End::Unfit("AXe is not installed".to_owned()));
                };
                let stream = Stream::start(axe.clone(), &self.udid, hand, pace, stage);
                stream
                    .map(|stream| Box::new(stream) as Box<dyn Running>)
                    .map_err(|error| End::Broke(error.to_string()))
            }
            (Way::Shots, ..) => {
                let hand = self.axe_hand(&stage);
                Ok(Box::new(Shots::start(self.camera(), hand, pace, stage)))
            }
            _ => Err(End::Unfit("it is not installed".to_owned())),
        }
    }

    fn power(&mut self) -> Power {
        let listed = self
            .simctl
            .simctl
            .text(&["list", "devices", "--json"], QUICK)
            .map_err(DeviceError::from);
        match listed.and_then(|json| power_of(&json, &self.udid)) {
            Ok(power) => power,
            Err(error) => {
                tracing::debug!(%error, "simctl did not say whether the simulator runs");
                Power::On
            }
        }
    }
}
