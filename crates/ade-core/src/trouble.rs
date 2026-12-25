use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::guest::GuestTrouble;
use crate::time;

const MIDDLEMEN: [&str; 2] = ["proxy", "certificate"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limit {
    FiveHour,
    Weekly,
    Model(String),
    Spend,
    Unnamed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Limit(Limit),
    Overloaded,
    ServerFault,
    SignedOut,
    SignInExpired,
    AccountRefused,
    AccountOnHold,
    KeyRefused,
    Billing,
    Offline,
    ModelMissing,
    ContextFull,
    AnswerTooLong,
    Refused,
    CloudAccess,
    Unknown,
    RanUnasked,
    RanAnother,
    OwnLimit,
    NotInstalled,
    NotStarted,
    FolderMissing,
    FolderRefused,
    ConversationGone,
    Crashed { code: i32 },
    Killed { signal: Option<i32> },
    Cut,
    Guest(GuestTrouble),
}

const OF_ONE_AGENT: [Cause; 16] = [
    Cause::Limit(Limit::Spend),
    Cause::Limit(Limit::Unnamed),
    Cause::Overloaded,
    Cause::ServerFault,
    Cause::AccountRefused,
    Cause::AccountOnHold,
    Cause::KeyRefused,
    Cause::Billing,
    Cause::Offline,
    Cause::ModelMissing,
    Cause::ContextFull,
    Cause::AnswerTooLong,
    Cause::Refused,
    Cause::RanUnasked,
    Cause::RanAnother,
    Cause::OwnLimit,
];

impl Cause {
    pub fn told_by(brief: &str) -> Option<Self> {
        let told = Told::exactly(brief.trim())?;
        let mut known = OF_ONE_AGENT.iter();
        known.find(|cause| cause.told() == told).cloned()
    }

    pub fn told(&self) -> Told {
        match self {
            Cause::Limit(Limit::Spend) => Told::SpendLimit,
            Cause::Limit(_) => Told::PlanLimit,
            Cause::Overloaded => Told::Overloaded,
            Cause::ServerFault => Told::ServerError,
            Cause::SignedOut => Told::SignedOut,
            Cause::SignInExpired => Told::SignInExpired,
            Cause::AccountRefused => Told::AccountNotAllowed,
            Cause::AccountOnHold => Told::AccountOnHold,
            Cause::KeyRefused => Told::KeyNotAccepted,
            Cause::Billing => Told::PaymentProblem,
            Cause::Offline => Told::Offline,
            Cause::ModelMissing => Told::ModelMissing,
            Cause::ContextFull => Told::ConversationTooLong,
            Cause::AnswerTooLong => Told::AnswerCutOff,
            Cause::Refused => Told::RequestRefused,
            Cause::CloudAccess => Told::NoCloudAccess,
            Cause::Unknown => Told::StoppedUnknown,
            Cause::RanUnasked => Told::RanWithoutAsking,
            Cause::RanAnother => Told::RanSomethingElse,
            Cause::OwnLimit => Told::ReachedItsOwnLimit,
            Cause::NotInstalled => Told::NotInstalled,
            Cause::NotStarted => Told::NotStarted,
            Cause::FolderMissing => Told::FolderMissing,
            Cause::FolderRefused => Told::FolderNotTrusted,
            Cause::ConversationGone => Told::ConversationGone,
            Cause::Crashed { .. } => Told::Crashed,
            Cause::Killed { .. } => Told::Killed,
            Cause::Cut => Told::UstaClosed,
            Cause::Guest(trouble) => trouble.told(),
        }
    }

    pub fn brief(&self) -> String {
        self.told().in_english()
    }

    pub fn said(&self) -> String {
        self.told().say()
    }

    pub fn ended_the_agent(&self) -> bool {
        matches!(
            self,
            Cause::NotInstalled
                | Cause::NotStarted
                | Cause::FolderMissing
                | Cause::FolderRefused
                | Cause::ConversationGone
                | Cause::Crashed { .. }
                | Cause::Killed { .. }
                | Cause::Cut
                | Cause::Guest(_)
        )
    }

    pub fn stops_every_agent(&self) -> bool {
        self.needs_an_account()
            || matches!(
                self,
                Cause::Limit(_)
                    | Cause::Overloaded
                    | Cause::Offline
                    | Cause::Billing
                    | Cause::KeyRefused
            )
    }

    pub fn is_read_at_the_start(&self) -> bool {
        self.needs_an_account() || *self == Cause::KeyRefused
    }

    pub fn needs_an_account(&self) -> bool {
        matches!(
            self,
            Cause::SignedOut | Cause::SignInExpired | Cause::AccountRefused
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trouble {
    pub cause: Cause,
    pub since: DateTime<Utc>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub said: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub resets_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub cut_short: bool,
    #[serde(default)]
    pub is_over: bool,
}

impl Trouble {
    pub fn new(cause: Cause) -> Self {
        Self {
            cause,
            since: time::now(),
            code: None,
            said: None,
            model: None,
            resets_at: None,
            cut_short: false,
            is_over: false,
        }
    }

    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn with_words(mut self, said: impl Into<String>) -> Self {
        self.said = Some(said.into()).filter(|said| !said.trim().is_empty());
        self
    }

    pub fn with_model(mut self, model: Option<String>) -> Self {
        self.model = model;
        self
    }

    pub fn cutting_short(mut self, cut_short: bool) -> Self {
        self.cut_short = cut_short;
        self
    }

    pub fn resetting(mut self, at: Option<DateTime<Utc>>) -> Self {
        self.resets_at = at;
        self
    }

    pub fn is_behind_a_middleman(&self) -> bool {
        let words = self.said.as_deref().unwrap_or_default().to_lowercase();
        self.cause == Cause::Offline && MIDDLEMEN.iter().any(|middleman| words.contains(middleman))
    }

    pub fn is_over_at(&self, now: DateTime<Utc>) -> bool {
        self.is_over || self.resets_at.is_some_and(|at| at <= now)
    }

    pub fn only_time_helps(&self, now: DateTime<Utc>) -> bool {
        let is_shared = matches!(
            self.cause,
            Cause::Limit(Limit::FiveHour | Limit::Weekly | Limit::Unnamed)
        );
        is_shared && self.left(now).is_some()
    }

    pub fn left(&self, now: DateTime<Utc>) -> Option<TimeDelta> {
        self.resets_at
            .map(|at| at - now)
            .filter(|left| *left > TimeDelta::zero() && !self.is_over)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000 + minutes * 60, 0).unwrap()
    }

    fn limit(kind: Limit, minutes: i64) -> Trouble {
        let mut trouble = Trouble::new(Cause::Limit(kind));
        trouble.since = at(0);
        trouble.resetting(Some(at(minutes)))
    }

    #[test]
    fn a_limit_is_over_when_its_time_has_come() {
        let trouble = limit(Limit::FiveHour, 130);
        assert!(!trouble.is_over_at(at(129)));
        assert_eq!(trouble.left(at(120)), Some(TimeDelta::minutes(10)));
        assert!(trouble.is_over_at(at(130)));
        assert_eq!(trouble.left(at(130)), None);
    }

    #[test]
    fn a_trouble_without_a_time_is_over_only_when_somebody_says_so() {
        let mut trouble = Trouble::new(Cause::Limit(Limit::Unnamed));
        assert!(!trouble.is_over_at(at(1_000_000)));
        trouble.is_over = true;
        assert!(trouble.is_over_at(at(0)));
    }

    #[test]
    fn only_a_limit_of_the_whole_plan_leaves_nothing_to_do() {
        for kind in [Limit::FiveHour, Limit::Weekly, Limit::Unnamed] {
            let limit = limit(kind, 130);
            assert!(limit.only_time_helps(at(129)), "{limit:?}");
            assert!(!limit.only_time_helps(at(130)), "{limit:?}");
        }
        assert!(!limit(Limit::Model("Opus".to_owned()), 130).only_time_helps(at(0)));
        assert!(!limit(Limit::Spend, 130).only_time_helps(at(0)));
        assert!(!Trouble::new(Cause::Limit(Limit::FiveHour)).only_time_helps(at(0)));
        assert!(!Trouble::new(Cause::Offline).only_time_helps(at(0)));
    }

    #[test]
    fn a_cause_is_known_by_its_short_words() {
        for cause in OF_ONE_AGENT {
            assert_eq!(Cause::told_by(&cause.brief()), Some(cause));
        }
        assert_eq!(Cause::told_by("The tests are red"), None);
    }

    #[test]
    fn a_proxy_or_a_certificate_stands_between() {
        let offline = |said: &str| Trouble::new(Cause::Offline).with_words(said);
        assert!(offline("The proxy refused the connection").is_behind_a_middleman());
        assert!(offline("SSL certificate verification failed").is_behind_a_middleman());
        assert!(!offline("Unable to connect to API (ENOTFOUND)").is_behind_a_middleman());
        assert!(!Trouble::new(Cause::Offline).is_behind_a_middleman());
    }

    #[test]
    fn what_was_written_down_reads_back() {
        let trouble = limit(Limit::Model("Opus".to_owned()), 5)
            .with_code("rate_limit")
            .with_words("You've hit your Opus limit · resets 3:45pm");
        let text = serde_json::to_string(&trouble).unwrap();
        assert_eq!(serde_json::from_str::<Trouble>(&text).unwrap(), trouble);
        let bare = r#"{"cause":{"crashed":{"code":3}},"since":"2026-12-23T10:00:00Z"}"#;
        let read: Trouble = serde_json::from_str(bare).unwrap();
        assert_eq!(read.cause, Cause::Crashed { code: 3 });
        assert!(read.cause.ended_the_agent() && !read.is_over);
    }
}
