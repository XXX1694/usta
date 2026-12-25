use std::path::PathBuf;
use std::time::Duration;

use ade_core::{Program, find_program};

use crate::seen::Seen;

const NAME: &str = "lsof";
const PLACE: &str = "/usr/sbin";
const QUICK: Duration = Duration::from_secs(10);
const HIDDEN_SPACE: &str = "\\x20";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holder {
    Service {
        name: String,
        project: Option<String>,
    },
    Program {
        name: String,
        process: u32,
    },
}

#[derive(Clone, Debug)]
pub struct Lsof {
    program: Program,
}

impl Lsof {
    pub fn locate() -> Option<Self> {
        let path = find_program(NAME, &[PathBuf::from(PLACE)])?;
        Some(Self::at(Program::at(path)))
    }

    pub fn at(program: Program) -> Self {
        Self {
            program: program.unattended(),
        }
    }

    pub fn holder(&self, port: u16) -> Option<Holder> {
        let at = format!("-iTCP:{port}");
        let words = ["+c", "0", "-nP", &at, "-sTCP:LISTEN", "-F", "pcn"];
        let answer = self.program.ask(&words, QUICK).ok()?;
        program_in(&answer.text())
    }
}

impl Seen {
    pub fn holder(&self, port: u16, wanted_by: &str) -> Option<Holder> {
        let here = self.services.iter().map(|known| {
            let is_itself = known.name == wanted_by && known.copy.is_none();
            let is_up = known.condition.is_up() && !is_itself;
            (&known.name, &known.project, is_up, &known.ports)
        });
        let others = self
            .others
            .iter()
            .map(|known| (&known.name, &known.project, known.is_up, &known.ports));
        let (name, project, ..) = here.chain(others).find(|(_, _, is_up, ports)| {
            *is_up && ports.iter().any(|known| known.published == port)
        })?;
        Some(Holder::Service {
            name: name.clone(),
            project: project.clone(),
        })
    }
}

fn program_in(printed: &str) -> Option<Holder> {
    let mut process = None;
    for line in printed.lines() {
        if let Some(number) = line.strip_prefix('p') {
            process = number.parse().ok();
        } else if let (Some(name), Some(process)) = (line.strip_prefix('c'), process) {
            let name = name.replace(HIDDEN_SPACE, " ");
            return Some(Holder::Program { name, process });
        }
    }
    None
}
