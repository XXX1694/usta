use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::ProjectId;
use crate::time;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    IosSim,
    Android,
    Web,
    Runtime,
}

impl Surface {
    pub const ALL: [Surface; 4] = [
        Surface::IosSim,
        Surface::Android,
        Surface::Web,
        Surface::Runtime,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Surface::IosSim => "iOS Sim",
            Surface::Android => "Android",
            Surface::Web => "Web",
            Surface::Runtime => "Runtime",
        }
    }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub root: PathBuf,
    pub stack: Option<String>,
    pub surfaces: Vec<Surface>,
    pub max_slots: u8,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Project {
    pub const DEFAULT_SLOTS: u8 = 2;
    pub const SLOT_RANGE: std::ops::RangeInclusive<u8> = 1..=4;

    pub fn new(name: impl Into<String>, root: impl Into<PathBuf>) -> Self {
        let created_at = time::now();
        Self {
            id: ProjectId::new(),
            name: name.into(),
            root: root.into(),
            stack: None,
            surfaces: Vec::new(),
            max_slots: Self::DEFAULT_SLOTS,
            created_at,
            updated_at: created_at,
        }
    }

    pub fn with_id(mut self, id: ProjectId) -> Self {
        self.id = id;
        self
    }

    pub fn with_stack(mut self, stack: impl Into<String>) -> Self {
        self.stack = Some(stack.into());
        self
    }

    pub fn with_surfaces(mut self, surfaces: impl IntoIterator<Item = Surface>) -> Self {
        self.surfaces.clear();
        for surface in surfaces {
            if !self.surfaces.contains(&surface) {
                self.surfaces.push(surface);
            }
        }
        self
    }

    pub fn with_max_slots(mut self, max_slots: u8) -> Self {
        self.max_slots = max_slots.clamp(*Self::SLOT_RANGE.start(), *Self::SLOT_RANGE.end());
        self
    }

    pub fn with_timestamps(mut self, created_at: DateTime<Utc>, updated_at: DateTime<Utc>) -> Self {
        self.created_at = created_at;
        self.updated_at = updated_at;
        self
    }

    pub fn has_surface(&self, surface: Surface) -> bool {
        self.surfaces.contains(&surface)
    }

    pub fn touch(&mut self) {
        self.updated_at = time::now();
    }
}
