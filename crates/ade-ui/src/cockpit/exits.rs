use std::ops::Range;

use ade_bridge::Greeting;
use ade_core::{AgentKind, AgentStatus, BusEvent, Cause, SessionId, TaskSession, Trouble, time};
use chrono::TimeDelta;
use gpui_kit::{App, Context};

use super::{Cockpit, Link};
use crate::terminal::without_gaps;

const EXITED: &str = "The agent exited";
const STOPPED: &str = "The agent was stopped by a signal";
const NOT_STARTED: &str = "The agent did not start";
const AT_ONCE: TimeDelta = TimeDelta::seconds(15);
const NOT_FOUND: i32 = 127;
const DECLINED: i32 = 1;
const BY_SIGNAL: i32 = 128;
const SIGNALS: Range<i32> = 129..160;
const FAULTS: [i32; 6] = [4, 5, 6, 8, 10, 11];
const LAST_LINES: usize = 12;
const NO_FOLDER: &str = "the working directory";
const REFUSED: &str = "isn'ttrusted";
const QUESTION: &str = "trustthis";
const NO_CONVERSATION: &str = "noconversationfound";

#[derive(Clone, Debug, Default)]
struct Exit {
    code: Option<i32>,
    signal: Option<i32>,
    was_heard: bool,
    is_young: bool,
    greeting: Option<Greeting>,
    said: String,
}

impl Exit {
    fn signal(&self) -> Option<i32> {
        let told = self.code.filter(|code| SIGNALS.contains(code));
        self.signal.or(told.map(|code| code - BY_SIGNAL))
    }

    fn never_ran(&self) -> bool {
        self.signal.is_some() && !self.was_heard && self.said.trim().is_empty()
    }

    fn cause(&self) -> Option<Cause> {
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
        let said = without_gaps(&self.said);
        let was_asked = self.greeting == Some(Greeting::Trust) && said.contains(QUESTION);
        let refused = was_asked || said.contains(REFUSED);
        match self.code {
            Some(NOT_FOUND) => Cause::NotInstalled,
            Some(DECLINED) if said.contains(NO_CONVERSATION) => Cause::ConversationGone,
            Some(DECLINED) if refused => Cause::FolderRefused,
            _ => Cause::NotStarted,
        }
    }

    fn told(&self) -> Option<String> {
        self.signal()
            .map(|signal| format!("signal {signal}"))
            .or(self.code.map(|code| format!("exit code {code}")))
    }
}

fn plain_end(code: Option<i32>) -> (AgentStatus, String) {
    match code {
        Some(0) => (AgentStatus::Done, EXITED.to_owned()),
        Some(code) => (AgentStatus::Failed, format!("{EXITED} with code {code}")),
        None => (AgentStatus::Failed, STOPPED.to_owned()),
    }
}

impl Cockpit {
    fn has_begun_a_turn(&self, session: &TaskSession) -> bool {
        session
            .turn_started_at
            .zip(self.started_at(session.id))
            .is_some_and(|(turn, since)| turn >= since)
    }

    pub(super) fn starts_again(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        let is_unheard = self.state.session(id).is_some_and(|session| {
            self.agent_link(session) != Link::Heard && !self.has_begun_a_turn(session)
        });
        is_unheard
            && self
                .terminals
                .update(cx, |terminals, cx| terminals.agent_starts_again(id, cx))
    }

    pub(super) fn agent_exited(
        &mut self,
        id: SessionId,
        code: Option<i32>,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.state.session(id).cloned() else {
            return;
        };
        let has_begun = self.has_begun_a_turn(&session);
        let since = self.started_at(id);
        let is_young = since.is_some_and(|since| time::now() - since < AT_ONCE);
        let was_heard = self.agent_link(&session) == Link::Heard;
        if session.agent != AgentKind::Claude {
            let (status, note) = plain_end(code);
            return self.settle(id, status, note, cx);
        }
        let exit = Exit {
            code,
            signal: self
                .terminals
                .read(cx)
                .agent(id)
                .and_then(|tab| tab.view.read(cx).signal()),
            was_heard: was_heard || has_begun,
            is_young: is_young && !has_begun,
            greeting: self.greets(id),
            said: self.last_words(id, cx),
        };
        let Some(cause) = exit.cause() else {
            return self.settle(id, AgentStatus::Done, EXITED.to_owned(), cx);
        };
        let was_at_work = session.agent_status == AgentStatus::Working
            || session
                .trouble
                .as_ref()
                .is_some_and(|known| known.cut_short);
        let words = match cause {
            Cause::Killed { .. } => String::new(),
            _ => exit.said.clone(),
        };
        let mut trouble = Trouble::new(cause)
            .cutting_short(was_at_work)
            .with_words(words);
        trouble.code = exit.told();
        self.end_in_trouble(id, trouble, cx);
    }

    pub(super) fn agent_failed(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let reason = self
            .terminals
            .read(cx)
            .agent(id)
            .and_then(|tab| tab.view.read(cx).failure().map(str::to_owned))
            .unwrap_or_default();
        let is_claude = self
            .state
            .session(id)
            .is_some_and(|session| session.agent == AgentKind::Claude);
        if !is_claude {
            return self.settle(id, AgentStatus::Failed, NOT_STARTED.to_owned(), cx);
        }
        self.look_at_the_ground(cx);
        let cause = if reason.starts_with(NO_FOLDER) {
            Cause::FolderMissing
        } else {
            Cause::NotStarted
        };
        self.end_in_trouble(id, Trouble::new(cause).with_words(reason), cx);
    }

    fn end_in_trouble(&mut self, id: SessionId, trouble: Trouble, cx: &mut Context<Self>) {
        let note = trouble.cause.brief().to_owned();
        self.settle_with(id, AgentStatus::Failed, note, Some(trouble), cx);
    }

    fn last_words(&self, id: SessionId, cx: &App) -> String {
        self.terminals
            .read(cx)
            .agent(id)
            .and_then(|tab| tab.view.read(cx).last_lines(LAST_LINES))
            .unwrap_or_default()
    }

    pub fn ease(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let Some(current) = self.state.session(id) else {
            return;
        };
        let mut session = TaskSession::clone(current);
        match &mut session.trouble {
            Some(trouble) if !trouble.is_over => trouble.is_over = true,
            _ => return,
        }
        session.touch();
        self.dispatch(BusEvent::Session(session.into()), cx);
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
