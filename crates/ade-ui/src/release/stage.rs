use std::path::PathBuf;
use std::sync::Arc;

use ade_release::{Back, Fault, Going, Staged};

use crate::feather::Mood;

const WHOLE: u8 = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    Fault(Fault),
    DidNotStart,
}

impl From<Back> for Trouble {
    fn from(back: Back) -> Self {
        match back {
            Back::DidNotStart => Self::DidNotStart,
            Back::Refused(fault) => Self::Fault(fault),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) enum Stage {
    #[default]
    Out,
    Coming(Arc<Going>),
    Ready(Staged),
    Waiting(Staged),
    Leaving(Staged),
    Downloaded(PathBuf),
    Failed(Trouble),
}

impl Stage {
    pub(super) fn mood(&self) -> Mood {
        let of = |percent: u8| f32::from(percent) / f32::from(WHOLE);
        match self {
            Stage::Coming(going) if going.is_checking() => Mood::Checked,
            Stage::Coming(going) => Mood::Filled(of(going.percent())),
            Stage::Failed(Trouble::Fault(Fault::Stopped { at })) => Mood::Broken(of(*at)),
            Stage::Failed(_) => Mood::Broken(1.0),
            _ => Mood::Whole,
        }
    }

    pub(super) fn staged(&self) -> Option<&Staged> {
        match self {
            Stage::Ready(staged) | Stage::Waiting(staged) | Stage::Leaving(staged) => Some(staged),
            _ => None,
        }
    }
}
