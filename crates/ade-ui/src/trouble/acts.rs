use ade_core::{Cause, GuestTrouble, Limit, Trouble};
use ade_words as say;
use chrono::{DateTime, Utc};

const USAGE: &str = "https://claude.ai/settings/usage";
const BILLING: &str = "https://claude.ai/settings/billing";
const KEY_BILLING: &str = "https://platform.claude.com/settings/billing";
const ON_HOLD: &str = "https://claude.ai/restricted";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    GoOn,
    Resume,
    StartAgain,
    SignIn,
    Install,
    InstallHooks,
    PickModel,
    Compact,
    EditMessage,
    SendAgain,
    ShowTerminal,
    AnswerThere,
    OpenShell,
    OpenTheGuest,
    SeeChanges,
    NewSession,
    OpenPage(&'static str),
    Repair(&'static str),
}

impl Act {
    pub fn leads_to_the_terminal(self) -> bool {
        matches!(self, Act::AnswerThere | Act::ShowTerminal)
    }

    pub fn label(self) -> &'static str {
        match self {
            Act::GoOn => say::trouble::go_on(),
            Act::Resume => say::trouble::resume(),
            Act::StartAgain => say::trouble::start_again(),
            Act::SignIn => say::trouble::sign_in_dots(),
            Act::Install => say::trouble::install_claude_code_dots(),
            Act::InstallHooks => say::trouble::install_hooks(),
            Act::PickModel => say::trouble::choose_another_model(),
            Act::Compact => say::trouble::compact(),
            Act::EditMessage => say::trouble::edit_message(),
            Act::SendAgain => say::trouble::send_again(),
            Act::ShowTerminal => say::trouble::show_terminal(),
            Act::AnswerThere => say::trouble::answer_in_terminal(),
            Act::OpenShell => say::trouble::open_terminal(),
            Act::OpenTheGuest => say::guests::open_it_in_the_terminal(),
            Act::SeeChanges => say::guests::see_the_changes(),
            Act::NewSession => say::guests::new_session(),
            Act::OpenPage(USAGE) => say::trouble::open_usage_settings(),
            Act::OpenPage(ON_HOLD) => say::trouble::open_account_page(),
            Act::OpenPage(_) => say::trouble::open_billing(),
            Act::Repair(label) => label,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Acts {
    pub main: Option<Act>,
    pub also: Option<Act>,
    pub rests: bool,
}

impl Acts {
    pub fn only(main: Act) -> Self {
        Self {
            main: Some(main),
            ..Self::default()
        }
    }

    pub fn and(mut self, also: Act) -> Self {
        self.also = Some(also);
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Case {
    pub runs: bool,
    pub returns: bool,
    pub has_a_terminal: bool,
    pub pays_by_key: bool,
}

pub fn acts(trouble: &Trouble, now: DateTime<Utc>, case: Case) -> Acts {
    let back = match case.returns {
        true => Act::Resume,
        false => Act::StartAgain,
    };
    let going_on = match case.returns && trouble.cut_short {
        true => Act::GoOn,
        false => back,
    };
    if trouble.is_over_at(now) {
        return Acts::only(going_on);
    }
    let on = if case.runs { Act::GoOn } else { going_on };
    let looking = |acts: Acts| match case.has_a_terminal {
        true => acts.and(Act::ShowTerminal),
        false => acts,
    };
    match &trouble.cause {
        Cause::Limit(Limit::Model(_)) | Cause::ModelMissing => Acts::only(Act::PickModel),
        Cause::Limit(Limit::Spend) => Acts::only(Act::OpenPage(USAGE)).and(on),
        Cause::Limit(_) => Acts {
            rests: trouble.resets_at.is_some(),
            ..Acts::only(on)
        },
        Cause::Overloaded => Acts::only(on).and(Act::PickModel),
        Cause::ServerFault
        | Cause::Offline
        | Cause::AnswerTooLong
        | Cause::RanUnasked
        | Cause::RanAnother
        | Cause::OwnLimit => Acts::only(on),
        Cause::SignedOut | Cause::SignInExpired | Cause::AccountRefused => Acts::only(Act::SignIn),
        Cause::AccountOnHold => Acts::only(Act::OpenPage(ON_HOLD)).and(on),
        Cause::KeyRefused | Cause::CloudAccess => Acts::only(Act::OpenShell).and(on),
        Cause::Billing if case.pays_by_key => Acts::only(Act::OpenPage(KEY_BILLING)).and(on),
        Cause::Billing => Acts::only(Act::OpenPage(BILLING)).and(on),
        Cause::ContextFull if case.runs => Acts::only(Act::Compact),
        Cause::ContextFull => Acts::only(back),
        Cause::Refused if case.runs => Acts::only(Act::EditMessage),
        Cause::Refused => Acts::only(Act::EditMessage).and(back),
        Cause::Unknown => looking(Acts::only(on)),
        Cause::NotInstalled => Acts::only(Act::Install),
        Cause::NotStarted => looking(Acts::only(Act::StartAgain)),
        Cause::FolderMissing => {
            Acts::only(Act::StartAgain).and(Act::Repair(say::trouble::find_folder_dots()))
        }
        Cause::FolderRefused | Cause::ConversationGone => Acts::only(Act::StartAgain),
        Cause::Crashed { .. } | Cause::Killed { .. } | Cause::Cut => Acts::only(going_on),
        Cause::Guest(GuestTrouble::Closed { .. } | GuestTrouble::Deaf) => Acts::only(going_on),
        Cause::Guest(_) => Acts::only(Act::StartAgain),
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000, 0).unwrap()
    }

    const RUNS: Case = Case {
        runs: true,
        returns: true,
        has_a_terminal: true,
        pays_by_key: false,
    };
    const RESTS: Case = Case {
        runs: false,
        has_a_terminal: false,
        ..RUNS
    };
    const NEVER_SPOKE: Case = Case {
        returns: false,
        ..RESTS
    };

    fn stopped(cause: Cause) -> Trouble {
        let mut trouble = Trouble::new(cause).cutting_short(true);
        trouble.since = now();
        trouble
    }

    #[test]
    fn continue_rests_until_the_limit_is_over() {
        let limit =
            stopped(Cause::Limit(Limit::FiveHour)).resetting(Some(now() + TimeDelta::minutes(10)));
        let waiting = acts(&limit, now(), RUNS);
        assert_eq!((waiting.main, waiting.rests), (Some(Act::GoOn), true));
        let over = acts(&limit, now() + TimeDelta::minutes(10), RUNS);
        assert_eq!((over.main, over.rests), (Some(Act::GoOn), false));
        let untold = acts(&stopped(Cause::Limit(Limit::Unnamed)), now(), RUNS);
        assert!(!untold.rests, "nobody knows when, so it may be tried");
    }

    #[test]
    fn every_trouble_that_passed_leads_on() {
        for cause in [
            Cause::SignedOut,
            Cause::Offline,
            Cause::ContextFull,
            Cause::ModelMissing,
        ] {
            let mut trouble = stopped(cause);
            assert_ne!(acts(&trouble, now(), RUNS).main, None, "{trouble:?}");
            trouble.is_over = true;
            assert_eq!(
                acts(&trouble, now(), RUNS),
                Acts::only(Act::GoOn),
                "{trouble:?}"
            );
        }
    }

    #[test]
    fn an_agent_that_fell_goes_on_only_when_it_was_at_work() {
        let crash = |cut_short| Trouble::new(Cause::Crashed { code: 1 }).cutting_short(cut_short);
        let main = |trouble: &Trouble, case| acts(trouble, now(), case).main;
        assert_eq!(main(&crash(true), RESTS), Some(Act::GoOn));
        assert_eq!(main(&crash(false), RESTS), Some(Act::Resume));
        assert_eq!(main(&crash(true), NEVER_SPOKE), Some(Act::StartAgain));
    }

    #[test]
    fn no_button_needs_an_agent_that_does_not_run() {
        let needs_one = |act| matches!(act, Act::Compact | Act::ShowTerminal | Act::SendAgain);
        for cause in [
            Cause::Limit(Limit::FiveHour),
            Cause::Limit(Limit::Spend),
            Cause::Overloaded,
            Cause::ServerFault,
            Cause::AccountOnHold,
            Cause::KeyRefused,
            Cause::Billing,
            Cause::Offline,
            Cause::ContextFull,
            Cause::AnswerTooLong,
            Cause::Refused,
            Cause::CloudAccess,
            Cause::Unknown,
            Cause::NotStarted,
            Cause::ConversationGone,
            Cause::Crashed { code: 1 },
            Cause::Cut,
        ] {
            for case in [RESTS, NEVER_SPOKE] {
                let trouble = stopped(cause.clone());
                let acts = acts(&trouble, now(), case);
                let offered = [acts.main, acts.also];
                assert!(!offered.into_iter().flatten().any(needs_one), "{acts:?}");
                let runs_again = [Act::GoOn, Act::Resume, Act::StartAgain];
                assert!(
                    offered
                        .into_iter()
                        .flatten()
                        .any(|act| runs_again.contains(&act)),
                    "{trouble:?} {acts:?}"
                );
            }
        }
    }

    #[test]
    fn a_full_conversation_is_compacted_once_it_runs() {
        let full = stopped(Cause::ContextFull);
        assert_eq!(acts(&full, now(), RUNS), Acts::only(Act::Compact));
        assert_eq!(acts(&full, now(), RESTS), Acts::only(Act::Resume));
    }

    #[test]
    fn billing_opens_where_the_person_pays() {
        let billing = stopped(Cause::Billing);
        let page = |pays_by_key| {
            let case = Case {
                pays_by_key,
                ..RUNS
            };
            acts(&billing, now(), case).main
        };
        assert_eq!(page(true), Some(Act::OpenPage(KEY_BILLING)));
        assert_eq!(page(false), Some(Act::OpenPage(BILLING)));
        assert_eq!(Act::OpenPage(KEY_BILLING).label(), "Open billing");
    }
}
