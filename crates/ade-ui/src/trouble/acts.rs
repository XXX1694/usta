use ade_core::{Cause, Limit, Trouble};
use chrono::{DateTime, Utc};

const USAGE: &str = "https://claude.ai/settings/usage";
const BILLING: &str = "https://claude.ai/settings/billing";
const KEY_BILLING: &str = "https://platform.claude.com/settings/billing";
const FIND_THE_FOLDER: &str = "Find the folder…";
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
    OpenPage(&'static str),
    Repair(&'static str),
}

impl Act {
    pub fn label(self) -> &'static str {
        match self {
            Act::GoOn => "Continue",
            Act::Resume => "Resume",
            Act::StartAgain => "Start again",
            Act::SignIn => "Sign in…",
            Act::Install => "Install Claude Code…",
            Act::InstallHooks => "Install hooks",
            Act::PickModel => "Choose another model",
            Act::Compact => "Compact",
            Act::EditMessage => "Edit message",
            Act::SendAgain => "Send again",
            Act::ShowTerminal => "Show terminal",
            Act::AnswerThere => "Answer in terminal",
            Act::OpenShell => "Open terminal",
            Act::OpenPage(USAGE) => "Open usage settings",
            Act::OpenPage(ON_HOLD) => "Open account page",
            Act::OpenPage(_) => "Open billing",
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

pub fn acts(trouble: &Trouble, now: DateTime<Utc>, returns: bool, pays_by_key: bool) -> Acts {
    let going_on = match (returns, trouble.cut_short) {
        (true, true) => Act::GoOn,
        (true, false) => Act::Resume,
        (false, _) => Act::StartAgain,
    };
    if trouble.is_over_at(now) {
        return Acts::only(going_on);
    }
    match &trouble.cause {
        Cause::Limit(Limit::Model(_)) | Cause::ModelMissing => Acts::only(Act::PickModel),
        Cause::Limit(Limit::Spend) => Acts::only(Act::OpenPage(USAGE)).and(Act::GoOn),
        Cause::Limit(_) => Acts {
            rests: trouble.resets_at.is_some(),
            ..Acts::only(Act::GoOn)
        },
        Cause::Overloaded => Acts::only(Act::GoOn).and(Act::PickModel),
        Cause::ServerFault | Cause::Offline | Cause::AnswerTooLong => Acts::only(Act::GoOn),
        Cause::SignedOut | Cause::SignInExpired | Cause::AccountRefused => Acts::only(Act::SignIn),
        Cause::AccountOnHold => Acts::only(Act::OpenPage(ON_HOLD)),
        Cause::Billing if pays_by_key => Acts::only(Act::OpenPage(KEY_BILLING)).and(Act::GoOn),
        Cause::Billing => Acts::only(Act::OpenPage(BILLING)).and(Act::GoOn),
        Cause::ContextFull => Acts::only(Act::Compact),
        Cause::Refused => Acts::only(Act::EditMessage),
        Cause::CloudAccess => Acts::only(Act::OpenShell).and(Act::GoOn),
        Cause::Unknown => Acts::only(Act::GoOn).and(Act::ShowTerminal),
        Cause::NotInstalled => Acts::only(Act::Install),
        Cause::NotStarted => Acts::only(Act::StartAgain).and(Act::ShowTerminal),
        Cause::FolderMissing => Acts::only(Act::StartAgain).and(Act::Repair(FIND_THE_FOLDER)),
        Cause::FolderRefused => Acts::only(Act::StartAgain),
        Cause::Crashed { .. } | Cause::Killed { .. } | Cause::Cut => Acts::only(going_on),
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000, 0).unwrap()
    }

    fn stopped(cause: Cause) -> Trouble {
        let mut trouble = Trouble::new(cause).cutting_short(true);
        trouble.since = now();
        trouble
    }

    #[test]
    fn continue_rests_until_the_limit_is_over() {
        let limit =
            stopped(Cause::Limit(Limit::FiveHour)).resetting(Some(now() + TimeDelta::minutes(10)));
        let waiting = acts(&limit, now(), true, false);
        assert_eq!((waiting.main, waiting.rests), (Some(Act::GoOn), true));
        let over = acts(&limit, now() + TimeDelta::minutes(10), true, false);
        assert_eq!((over.main, over.rests), (Some(Act::GoOn), false));
        let untold = acts(&stopped(Cause::Limit(Limit::Unnamed)), now(), true, false);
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
            assert_ne!(acts(&trouble, now(), true, false).main, None, "{trouble:?}");
            trouble.is_over = true;
            assert_eq!(
                acts(&trouble, now(), true, false),
                Acts::only(Act::GoOn),
                "{trouble:?}"
            );
        }
    }

    #[test]
    fn an_agent_that_fell_goes_on_only_when_it_was_at_work() {
        let crash = |cut_short| Trouble::new(Cause::Crashed { code: 1 }).cutting_short(cut_short);
        let main = |trouble: &Trouble, returns| acts(trouble, now(), returns, false).main;
        assert_eq!(main(&crash(true), true), Some(Act::GoOn));
        assert_eq!(main(&crash(false), true), Some(Act::Resume));
        assert_eq!(main(&crash(true), false), Some(Act::StartAgain));
    }

    #[test]
    fn billing_opens_where_the_person_pays() {
        let billing = stopped(Cause::Billing);
        let page = |by_key| acts(&billing, now(), true, by_key).main;
        assert_eq!(page(true), Some(Act::OpenPage(KEY_BILLING)));
        assert_eq!(page(false), Some(Act::OpenPage(BILLING)));
        assert_eq!(Act::OpenPage(KEY_BILLING).label(), "Open billing");
    }
}
