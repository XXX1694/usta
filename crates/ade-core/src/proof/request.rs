use chrono::{DateTime, Utc};

use super::{Proof, ProvenCheck, Tone, latest};
use crate::ids::SessionId;
use crate::line_of_work::{Happened, Happening};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stood {
    #[default]
    Said,
    NotChecked,
    Passed,
    Fell,
}

impl Proof {
    pub(crate) fn of_a_request(
        session: SessionId,
        (words, at): (&str, DateTime<Utc>),
        done: &[Happening],
    ) -> Self {
        let mut proof = Self::begins(session, words, at);
        for it in done {
            match &it.what {
                Happened::Edited {
                    file,
                    added,
                    removed,
                } => {
                    proof.may_have_changed(it.until);
                    proof.edited(file, *added, *removed);
                }
                Happened::Checked {
                    check,
                    command,
                    passed,
                    ended,
                } => {
                    let heard = ProvenCheck {
                        name: check.clone(),
                        command: command.clone(),
                        passed: *passed,
                        ended: ended.clone(),
                        ..proof.check_heard(it.at, it.until)
                    };
                    latest(&mut proof.checks, heard);
                }
                Happened::Asked(_) | Happened::Committed(_) | Happened::WentBack { .. } => {}
            }
        }
        proof
    }

    pub fn stood(&self) -> Stood {
        let holds = self.checks_of_the_project_hold();
        match self.evidence().map(|evidence| evidence.tone) {
            Some(Tone::Failed) => Stood::Fell,
            Some(Tone::Proven) => Stood::Passed,
            Some(Tone::Open | Tone::Unable) if holds => Stood::Passed,
            Some(Tone::Open | Tone::Unable) => Stood::NotChecked,
            None if self.checks.iter().any(ProvenCheck::is_failed) => Stood::Fell,
            None if holds => Stood::Passed,
            None => Stood::Said,
        }
    }

    pub fn said_of_a_request(&self) -> Option<String> {
        let evidence = self.evidence();
        let is_open = evidence
            .as_ref()
            .is_none_or(|told| told.tone != Tone::Failed);
        if is_open && self.checks_of_the_project_hold() {
            return self.checks_said();
        }
        evidence
            .map(|told| told.line)
            .or_else(|| self.checks_said())
    }
}
