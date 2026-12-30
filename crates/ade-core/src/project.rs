use std::path::{Path, PathBuf};

use ade_words as say;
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
            Surface::IosSim => say::labels::ios_sim(),
            Surface::Android => "Android",
            Surface::Web => say::labels::web(),
            Surface::Runtime => say::labels::runtime(),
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
    #[serde(default)]
    pub position: u32,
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
            root: written_one_way(&root.into()),
            stack: None,
            surfaces: Vec::new(),
            max_slots: Self::DEFAULT_SLOTS,
            position: 0,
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

    pub fn with_position(mut self, position: u32) -> Self {
        self.position = position;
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

pub(crate) fn written_one_way(folder: &Path) -> PathBuf {
    folder.components().collect()
}

pub fn reordered(projects: &[Project], moved: ProjectId, to: usize) -> Vec<Project> {
    let mut order: Vec<&Project> = projects.iter().collect();
    order.sort_by_key(|project| (project.position, project.created_at, project.id));
    let Some(from) = order.iter().position(|project| project.id == moved) else {
        return Vec::new();
    };
    let project = order.remove(from);
    order.insert(to.min(order.len()), project);
    order
        .into_iter()
        .enumerate()
        .filter_map(|(index, project)| {
            let position = u32::try_from(index).unwrap_or(u32::MAX);
            (project.position != position).then(|| {
                let mut changed = project.clone().with_position(position);
                changed.touch();
                changed
            })
        })
        .collect()
}
