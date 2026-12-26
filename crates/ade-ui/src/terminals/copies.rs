use std::path::Path;

use ade_core::program::{Program, ProgramError};
use ade_host::launch::copy_of_a_talk;

use super::Terminals;
use crate::tokens::waits;

#[derive(Clone, Debug)]
pub struct Copier {
    shell: String,
    claude: String,
}

impl Copier {
    pub fn copies(
        &self,
        ids: (&str, &str),
        until: Option<&str>,
        folder: &Path,
    ) -> Result<(), ProgramError> {
        let refused = |detail: String| ProgramError::Failed {
            program: self.claude.clone(),
            detail,
        };
        let command = copy_of_a_talk(&self.shell, &self.claude, ids, until);
        let command = command.ok_or_else(|| refused(ids.0.to_owned()))?;
        let words: Vec<&str> = command.args.iter().map(String::as_str).collect();
        let program = Program::at(&command.program).in_folder(folder).unattended();
        let answer = program.ask(&words, waits::A_TALK_IS_COPIED)?;
        match answer.is_good() {
            true => Ok(()),
            false => Err(refused(answer.complaint())),
        }
    }
}

impl Terminals {
    pub fn copier(&self) -> Copier {
        Copier {
            shell: self.shell.clone(),
            claude: self.claude_program.clone(),
        }
    }
}
