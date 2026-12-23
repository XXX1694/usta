use ade_core::ProjectId;

use crate::cockpit::Cockpit;
use crate::fault::Fault;
use crate::toasts::Toast;

pub(super) struct Problem {
    fault: Fault,
    said: String,
}

impl From<Fault> for Problem {
    fn from(fault: Fault) -> Self {
        let said = format!("{}. {}", fault.headline(), fault.advice());
        Self { fault, said }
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
