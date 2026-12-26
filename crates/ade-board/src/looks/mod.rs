mod accepted;
mod beside;
mod calm;
mod changed;
pub(crate) mod screens;
mod shifted;

use std::path::PathBuf;

use ade_devices::live::{Area, Cut};
use serde::{Deserialize, Serialize};

pub use accepted::{Pair, Stands, accept, pairs};
pub use beside::side_by_side;
pub(crate) use calm::calm;
pub use changed::changed;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub file: PathBuf,
    pub size: (u32, u32),
    pub mood: String,
    pub moves: Vec<Rect>,
}

impl Rect {
    pub fn width(self) -> u32 {
        self.right.saturating_sub(self.left)
    }

    pub fn height(self) -> u32 {
        self.bottom.saturating_sub(self.top)
    }

    pub fn joined(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub fn meets(self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    pub fn grown(self, by: u32, (width, height): (u32, u32)) -> Self {
        Self {
            left: self.left.saturating_sub(by),
            top: self.top.saturating_sub(by),
            right: (self.right + by).min(width),
            bottom: (self.bottom + by).min(height),
        }
    }

    pub fn share_of(self, (width, height): (u32, u32)) -> Area {
        let share = |of: u32, whole: u32| of as f32 / whole.max(1) as f32;
        Area {
            left: share(self.left, width),
            top: share(self.top, height),
            width: share(self.width(), width),
            height: share(self.height(), height),
        }
    }
}

impl From<Cut> for Rect {
    fn from(cut: Cut) -> Self {
        Self {
            left: cut.left,
            top: cut.top,
            right: cut.right,
            bottom: cut.bottom,
        }
    }
}
