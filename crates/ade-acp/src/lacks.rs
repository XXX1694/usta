use ade_core::GuestTrouble;

use crate::process::Exit;
use crate::speech::{Refusal, WANTS_A_SIGN_IN};

const NOT_FOUND: i32 = 127;
const NOT_RUN: i32 = 126;
const NO_SUCH_FILE: &str = "no such file or directory";
const PLAIN_REFUSAL: &str = "authentication required";
const NOT_TRUSTED: [&str; 3] = ["untrustedworkspace", "not trusted", "untrusted"];
const NO_NODE: [&str; 4] = [
    "env: node:",
    "node: command not found",
    "node: no such file",
    "requires node",
];
const OLD_NODE: [&str; 3] = ["unsupported engine", "node.js version", "node version"];
const NO_SUCH_FLAG: [&str; 4] = [
    "unknown argument",
    "unknown option",
    "unknown arguments",
    "unrecognized option",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lacks {
    Program,
    SignIn,
    Access(String),
    Trust,
    Update,
    Node,
    Protocol(u64),
    Acp,
    Unknown(String),
}

impl Lacks {
    pub fn trouble(&self) -> (GuestTrouble, Option<&str>) {
        match self {
            Lacks::Program => (GuestTrouble::Program, None),
            Lacks::SignIn => (GuestTrouble::SignIn, None),
            Lacks::Access(said) => (GuestTrouble::Access, Some(said)),
            Lacks::Trust => (GuestTrouble::Trust, None),
            Lacks::Update => (GuestTrouble::Update, None),
            Lacks::Node => (GuestTrouble::Node, None),
            Lacks::Protocol(theirs) => (GuestTrouble::Protocol(*theirs), None),
            Lacks::Acp => (GuestTrouble::Acp, None),
            Lacks::Unknown(said) => (GuestTrouble::NotStarted, Some(said)),
        }
    }

    pub(crate) fn refused(refusal: &Refusal) -> Self {
        let said = refusal.said.trim();
        let words = said.to_lowercase();
        if is_about_trust(&words) {
            return Lacks::Trust;
        }
        if refusal.code != WANTS_A_SIGN_IN {
            return Lacks::Unknown(said.to_owned());
        }
        match words.trim_end_matches('.') {
            "" | PLAIN_REFUSAL => Lacks::SignIn,
            _ => Lacks::Access(said.to_owned()),
        }
    }

    pub(crate) fn left(exit: &Exit) -> Self {
        let words = exit.said.to_lowercase();
        let says = |known: &[&str]| known.iter().any(|known| words.contains(known));
        if says(&NO_NODE) || says(&OLD_NODE) {
            Lacks::Node
        } else if is_about_trust(&words) {
            Lacks::Trust
        } else if says(&NO_SUCH_FLAG) {
            Lacks::Update
        } else if is_not_there(exit.code, &words) {
            Lacks::Program
        } else {
            Lacks::Unknown(exit.said.clone())
        }
    }
}

fn is_not_there(code: Option<i32>, words: &str) -> bool {
    match code {
        Some(NOT_FOUND) => true,
        Some(NOT_RUN) => words.contains(NO_SUCH_FILE),
        _ => false,
    }
}

fn is_about_trust(words: &str) -> bool {
    NOT_TRUSTED.iter().any(|known| words.contains(known))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(code: i32, said: &str) -> Lacks {
        Lacks::left(&Exit {
            code: Some(code),
            signal: None,
            said: said.to_owned(),
        })
    }

    #[test]
    fn a_program_that_left_says_what_it_lacks() {
        assert_eq!(left(127, "sh: opencode: command not found"), Lacks::Program);
        assert_eq!(
            left(126, "sh: /work/agent: No such file or directory"),
            Lacks::Program
        );
        assert_eq!(
            left(126, "sh: /work/agent: Permission denied"),
            Lacks::Unknown("sh: /work/agent: Permission denied".to_owned())
        );
        assert_eq!(
            left(127, "env: node: No such file or directory"),
            Lacks::Node
        );
        assert_eq!(
            left(1, "Gemini CLI requires Node.js version 20"),
            Lacks::Node
        );
        assert_eq!(left(1, "Unknown argument: acp"), Lacks::Update);
        assert_eq!(
            left(55, "FatalUntrustedWorkspaceError: open it first"),
            Lacks::Trust
        );
        assert_eq!(left(3, "segfault"), Lacks::Unknown("segfault".to_owned()));
    }

    #[test]
    fn a_bare_refusal_is_a_sign_in_and_a_told_one_is_kept() {
        let refused = |code, said: &str| Lacks::refused(&Refusal::new(code, said));
        assert_eq!(
            refused(WANTS_A_SIGN_IN, "Authentication required."),
            Lacks::SignIn
        );
        assert_eq!(refused(WANTS_A_SIGN_IN, ""), Lacks::SignIn);
        let told = "This account is no longer served by Gemini CLI.";
        assert_eq!(
            refused(WANTS_A_SIGN_IN, told),
            Lacks::Access(told.to_owned())
        );
        assert_eq!(refused(-32_603, "boom"), Lacks::Unknown("boom".to_owned()));
    }
}
