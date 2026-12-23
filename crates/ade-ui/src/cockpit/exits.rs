use std::ops::Range;

use ade_bridge::Greeting;
use ade_core::{AgentKind, AgentStatus, BusEvent, Cause, SessionId, TaskSession, Trouble, time};
use chrono::TimeDelta;
use gpui_kit::{App, Context};

use super::Cockpit;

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

#[derive(Clone, Copy, Debug, Default)]
struct Exit {
    code: Option<i32>,
    signal: Option<i32>,
    at_once: bool,
    greeting: Option<Greeting>,
}

impl Exit {
    fn signal(self) -> Option<i32> {
        let told = self.code.filter(|code| SIGNALS.contains(code));
        self.signal.or(told.map(|code| code - BY_SIGNAL))
    }

    fn cause(self) -> Option<Cause> {
        if self.signal().is_none() && self.code == Some(0) {
            return None;
        }
        let is_fault = self.signal().is_some_and(|signal| FAULTS.contains(&signal));
        if self.at_once && (is_fault || self.signal().is_none() && self.code.is_some()) {
            return Some(match self.code {
                Some(NOT_FOUND) => Cause::NotInstalled,
                Some(DECLINED) if self.greeting == Some(Greeting::Trust) => Cause::FolderRefused,
                _ => Cause::NotStarted,
            });
        }
        match (self.signal(), self.code) {
            (Some(signal), _) if is_fault => Some(Cause::Crashed {
                code: BY_SIGNAL + signal,
            }),
            (Some(signal), _) => Some(Cause::Killed {
                signal: Some(signal),
            }),
            (None, None) => Some(Cause::Killed { signal: None }),
            (None, Some(code)) => Some(Cause::Crashed { code }),
        }
    }

    fn told(self) -> Option<String> {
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
    pub(super) fn agent_exited(
        &mut self,
        id: SessionId,
        code: Option<i32>,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.state.session(id).cloned() else {
            return;
        };
        let since = self.started_at(id);
        let has_begun = session
            .turn_started_at
            .zip(since)
            .is_some_and(|(turn, since)| turn >= since);
        let is_young = since.is_some_and(|since| time::now() - since < AT_ONCE);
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
            at_once: is_young && !has_begun,
            greeting: self.greets(id),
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
            _ => self.last_words(id, cx),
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

    fn exit(code: i32) -> Exit {
        Exit {
            code: Some(code),
            ..Exit::default()
        }
    }

    fn at_once(code: i32) -> Exit {
        Exit {
            at_once: true,
            ..exit(code)
        }
    }

    #[test]
    fn an_end_at_the_start_is_not_a_crash() {
        assert_eq!(at_once(127).cause(), Some(Cause::NotInstalled));
        for code in [1, 3, 126, 139] {
            assert_eq!(at_once(code).cause(), Some(Cause::NotStarted), "{code}");
        }
        let declined = Exit {
            greeting: Some(Greeting::Trust),
            ..at_once(1)
        };
        assert_eq!(declined.cause(), Some(Cause::FolderRefused));
    }

    #[test]
    fn who_leaves_at_once_without_an_error_has_simply_left() {
        assert_eq!(at_once(0).cause(), None);
        assert_eq!(exit(0).cause(), None);
    }

    #[test]
    fn an_end_after_that_tells_a_crash_from_a_kill() {
        for code in [3, 127, 139] {
            assert_eq!(exit(code).cause(), Some(Cause::Crashed { code }));
        }
        let by_nobody = Exit::default();
        assert_eq!(by_nobody.cause(), Some(Cause::Killed { signal: None }));
        let faulty = Exit {
            signal: Some(11),
            ..Exit::default()
        };
        assert_eq!(faulty.cause(), Some(Cause::Crashed { code: 139 }));
        assert_eq!(faulty.told().as_deref(), Some("signal 11"));
        let killed = Some(Cause::Killed { signal: Some(9) });
        assert_eq!(exit(137).cause(), killed);
        assert_eq!(at_once(137).cause(), killed);
    }
}
