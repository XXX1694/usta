use std::path::PathBuf;

use ade_files::Torn;

use super::Disk;
use crate::editor::memory::Memory;

#[derive(Default)]
pub struct Recall {
    pub memory: Memory,
    pub was_cut_off: bool,
    pub torn: Vec<Torn>,
    pub unsaved: Vec<PathBuf>,
}

impl Disk {
    pub fn recall(&self) -> Recall {
        let begun = self.begin();
        let memory = Memory::read(&self.home);
        Recall {
            was_cut_off: memory.as_ref().is_some_and(|memory| !memory.is_over),
            memory: memory.unwrap_or_default(),
            torn: begun.torn.clone(),
            unsaved: begun.unsaved.clone(),
        }
    }

    pub fn remembers(&self, memory: &Memory) {
        if let Err(error) = memory.write(&self.home) {
            tracing::warn!(%error, "what is open was not remembered");
        }
    }

    pub fn puts_back(&self, torn: &Torn) -> bool {
        let put_back = self.kept.put_back(torn);
        put_back
            .inspect_err(|error| tracing::warn!(%error, "a half written file was not put back"))
            .is_ok()
    }

    pub fn leaves_as_it_is(&self, torn: &Torn) {
        self.kept.leave(torn);
    }
}
