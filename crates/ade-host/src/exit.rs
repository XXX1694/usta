use std::ops::Range;

use ade_bridge::Greeting;
use ade_core::{AgentStatus, Cause};

pub const EXITED: &str = "The agent exited";
const STOPPED: &str = "The agent was stopped by a signal";
const NOT_FOUND: i32 = 127;
const DECLINED: i32 = 1;
const BY_SIGNAL: i32 = 128;
const SIGNALS: Range<i32> = 129..160;
const FAULTS: [i32; 6] = [4, 5, 6, 8, 10, 11];
const NO_FOLDER: &str = "the working directory";
const REFUSED: &str = "isn'ttrusted";
const QUESTION: &str = "trustthis";
const NO_CONVERSATION: &str = "noconversationfound";

#[derive(Clone, Debug, Default)]
pub struct Exit {
    pub code: Option<i32>,
    pub signal: Option<i32>,
    pub was_heard: bool,
    pub is_young: bool,
    pub greeting: Option<Greeting>,
    pub said: String,
}

impl Exit {
    fn signal(&self) -> Option<i32> {
        let told = self.code.filter(|code| SIGNALS.contains(code));
        self.signal.or(told.map(|code| code - BY_SIGNAL))
    }

    fn never_ran(&self) -> bool {
        self.signal.is_some() && !self.was_heard && self.said.trim().is_empty()
    }

    pub fn cause(&self) -> Option<Cause> {
        let signal = self.signal();
        if signal.is_none() && self.code == Some(0) {
            return None;
        }
        let is_fault = signal.is_some_and(|signal| FAULTS.contains(&signal));
        let ended_itself = is_fault || signal.is_none() && self.code.is_some();
        if self.never_ran() {
            return Some(Cause::NotStarted);
        }
        if ended_itself && !self.was_heard {
            return Some(self.failed_start());
        }
        if ended_itself && self.is_young {
            return Some(Cause::NotStarted);
        }
        Some(match (signal, self.code) {
            (Some(signal), _) if is_fault => Cause::Crashed {
                code: BY_SIGNAL + signal,
            },
            (Some(signal), _) => Cause::Killed {
                signal: Some(signal),
            },
            (None, None) => Cause::Killed { signal: None },
            (None, Some(code)) => Cause::Crashed { code },
        })
    }

    fn failed_start(&self) -> Cause {
        let said = squeezed(&self.said);
        let was_asked = self.greeting == Some(Greeting::Trust) && said.contains(QUESTION);
        let refused = was_asked || said.contains(REFUSED);
        match self.code {
            Some(NOT_FOUND) => Cause::NotInstalled,
            Some(DECLINED) if said.contains(NO_CONVERSATION) => Cause::ConversationGone,
            Some(DECLINED) if refused => Cause::FolderRefused,
            _ => Cause::NotStarted,
        }
    }

    pub fn told(&self) -> Option<String> {
        self.signal()
            .map(|signal| format!("signal {signal}"))
            .or(self.code.map(|code| format!("exit code {code}")))
    }
}

pub fn plain_end(code: Option<i32>) -> (AgentStatus, String) {
    match code {
        Some(0) => (AgentStatus::Done, EXITED.to_owned()),
        Some(code) => (AgentStatus::Failed, format!("{EXITED} with code {code}")),
        None => (AgentStatus::Failed, STOPPED.to_owned()),
    }
}

fn squeezed(text: &str) -> String {
    text.to_lowercase().split_whitespace().collect()
}

pub fn not_opened(reason: &str) -> Cause {
    match reason.starts_with(NO_FOLDER) {
        true => Cause::FolderMissing,
        false => Cause::NotStarted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unheard(code: i32) -> Exit {
        Exit {
            code: Some(code),
            ..Exit::default()
        }
    }

    fn heard(code: i32) -> Exit {
        Exit {
            was_heard: true,
            ..unheard(code)
        }
    }

    #[test]
    fn an_end_before_the_first_sign_of_life_is_a_failed_start() {
        assert_eq!(unheard(127).cause(), Some(Cause::NotInstalled));
        for code in [1, 3, 126, 139] {
            assert_eq!(unheard(code).cause(), Some(Cause::NotStarted), "{code}");
        }
        let young = Exit {
            is_young: true,
            ..heard(139)
        };
        assert_eq!(young.cause(), Some(Cause::NotStarted));
    }

    #[test]
    fn a_refusal_needs_the_question_and_not_only_a_new_folder() {
        let asked = |greeting, said: &str| {
            let exit = Exit {
                greeting,
                said: said.to_owned(),
                ..unheard(1)
            };
            exit.cause()
        };
        let no = "Claude Code didn't start because this folder isn't trusted.";
        assert_eq!(asked(Some(Greeting::Trust), no), Some(Cause::FolderRefused));
        assert_eq!(
            asked(Some(Greeting::Trust), "error: native binary not installed"),
            Some(Cause::NotStarted)
        );
        assert_eq!(asked(None, no), Some(Cause::FolderRefused));
        let question = "Trust this folder?";
        assert_eq!(
            asked(Some(Greeting::Trust), question),
            Some(Cause::FolderRefused)
        );
        assert_eq!(asked(None, question), Some(Cause::NotStarted));
    }

    #[test]
    fn a_conversation_that_is_gone_is_told_from_a_broken_start() {
        let gone = Exit {
            said: "No conversation found with session ID: 5f0c2d0e".to_owned(),
            ..unheard(1)
        };
        assert_eq!(gone.cause(), Some(Cause::ConversationGone));
    }

    #[test]
    fn the_reason_is_understood_however_the_terminal_cuts_it() {
        let cut_at = |said: &str, width: usize| {
            let letters: Vec<char> = said.chars().collect();
            let lines: Vec<String> = letters
                .chunks(width)
                .map(|line| line.iter().collect::<String>().trim_end().to_owned())
                .collect();
            let exit = Exit {
                said: lines.join("\n"),
                ..unheard(1)
            };
            exit.cause()
        };
        let no = "Claude Code didn't start because this folder isn't trusted.";
        let gone = "No conversation found with session ID: 5f0c2d0e";
        for width in 20..100 {
            assert_eq!(cut_at(no, width), Some(Cause::FolderRefused), "{width}");
            assert_eq!(
                cut_at(gone, width),
                Some(Cause::ConversationGone),
                "{width}"
            );
        }
    }

    #[test]
    fn who_leaves_without_an_error_has_simply_left() {
        assert_eq!(unheard(0).cause(), None);
        assert_eq!(heard(0).cause(), None);
    }

    #[test]
    fn an_end_after_that_tells_a_crash_from_a_kill() {
        for code in [3, 127, 139] {
            assert_eq!(heard(code).cause(), Some(Cause::Crashed { code }));
        }
        let by_nobody = Exit::default();
        assert_eq!(by_nobody.cause(), Some(Cause::Killed { signal: None }));
        let faulty = Exit {
            signal: Some(11),
            was_heard: true,
            ..Exit::default()
        };
        assert_eq!(faulty.cause(), Some(Cause::Crashed { code: 139 }));
        assert_eq!(faulty.told().as_deref(), Some("signal 11"));
        let killed = Some(Cause::Killed { signal: Some(9) });
        assert_eq!(heard(137).cause(), killed);
        assert_eq!(unheard(137).cause(), killed);
    }

    #[test]
    fn who_was_killed_before_a_word_has_never_started() {
        let silent = Exit {
            signal: Some(9),
            ..Exit::default()
        };
        assert_eq!(silent.cause(), Some(Cause::NotStarted));
        assert_eq!(silent.told().as_deref(), Some("signal 9"));
        let killed = Some(Cause::Killed { signal: Some(9) });
        let spoke = Exit {
            said: "almost there".to_owned(),
            ..silent.clone()
        };
        assert_eq!(spoke.cause(), killed);
        let heard = Exit {
            was_heard: true,
            ..silent
        };
        assert_eq!(heard.cause(), killed);
    }
}
