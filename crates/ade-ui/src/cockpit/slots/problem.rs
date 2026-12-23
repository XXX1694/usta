use ade_core::ProjectId;
use ade_git::Passing;

use super::{SlotRow, Worktrees};
use crate::cockpit::Cockpit;
use crate::fault::{FULL, Fault};
use crate::toasts::Toast;

pub(super) struct Problem {
    is_of_the_survey: bool,
    fault: Fault,
    said: String,
}

impl From<Fault> for Problem {
    fn from(fault: Fault) -> Self {
        let said = format!("{}. {}", fault.headline(), fault.advice());
        Self {
            is_of_the_survey: false,
            fault,
            said,
        }
    }
}

impl Problem {
    pub(super) fn of_the_survey(fault: Fault) -> Self {
        Self {
            is_of_the_survey: true,
            ..Self::from(fault)
        }
    }

    pub(super) fn passing(&self) -> Option<Passing> {
        self.fault.passing.clone()
    }

    pub(super) fn is_over(&self, found: &Worktrees, limit: u8, has_passed: bool) -> bool {
        let is_free = |row: &SlotRow| row.slot.holder.is_none() && row.slot.keeps_only_saved_work();
        let has_room = found.slots.len() < usize::from(limit) || found.slots.iter().any(is_free);
        self.is_of_the_survey || has_passed || (self.fault.name == FULL && has_room)
    }
}

impl Cockpit {
    pub fn slot_problem(&self, project: ProjectId) -> Option<&str> {
        let problem = self.slots.problems.get(&project)?;
        Some(problem.said.as_str())
    }

    pub fn slot_fault(&self, project: ProjectId) -> Option<&Fault> {
        let problem = self.slots.problems.get(&project)?;
        Some(&problem.fault)
    }

    pub(in crate::cockpit) fn forget_slot_problems(&mut self) {
        self.slots.problems.clear();
    }
}

pub(super) fn told(fault: &Fault) -> Toast {
    Toast::error(fault.advice().to_owned()).title(fault.headline().to_owned())
}
