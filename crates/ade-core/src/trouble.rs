use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::time;

const WAITED_OUT_WITHIN: TimeDelta = TimeDelta::hours(24);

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
    Billing,
    Offline,
    ModelMissing,
    ContextFull,
    AnswerTooLong,
    Refused,
    CloudAccess,
    Unknown,
    NotInstalled,
    NotStarted,
    FolderMissing,
    FolderRefused,
    Crashed { code: i32 },
    Killed { signal: Option<i32> },
    Cut,
}

impl Cause {
    pub fn brief(&self) -> &'static str {
        match self {
            Cause::Limit(Limit::Spend) => "Spend limit reached",
            Cause::Limit(_) => "Plan limit used up",
            Cause::Overloaded => "Claude is overloaded",
            Cause::ServerFault => "Claude had a server error",
            Cause::SignedOut => "Not signed in",
            Cause::SignInExpired => "Sign-in expired",
            Cause::AccountRefused => "This account is not allowed",
            Cause::AccountOnHold => "Account on hold",
            Cause::Billing => "Payment problem",
            Cause::Offline => "No connection to Claude",
            Cause::ModelMissing => "Model not available",
            Cause::ContextFull => "Conversation too long",
            Cause::AnswerTooLong => "Answer cut off",
            Cause::Refused => "Request not accepted",
            Cause::CloudAccess => "No access to your cloud",
            Cause::Unknown => "Stopped, reason unknown",
            Cause::NotInstalled => "Claude Code is not installed",
            Cause::NotStarted => "Claude Code did not start",
            Cause::FolderMissing => "Project folder is missing",
            Cause::FolderRefused => "Folder not trusted",
            Cause::Crashed { .. } => "Claude Code closed with an error",
            Cause::Killed { .. } => "Claude Code was stopped",
            Cause::Cut => "Usta closed while it worked",
        }
    }

    pub fn ended_the_agent(&self) -> bool {
        matches!(
            self,
            Cause::NotInstalled
                | Cause::NotStarted
                | Cause::FolderMissing
                | Cause::FolderRefused
                | Cause::Crashed { .. }
                | Cause::Killed { .. }
                | Cause::Cut
        )
    }

    pub fn stops_every_agent(&self) -> bool {
        self.needs_an_account()
            || matches!(
                self,
                Cause::Limit(_) | Cause::Overloaded | Cause::Offline | Cause::Billing
            )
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
    pub waits_alone: bool,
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
            waits_alone: false,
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
        let plan = matches!(self.cause, Cause::Limit(Limit::FiveHour | Limit::Weekly));
        self.waits_alone = plan && at.is_some_and(|at| at - self.since <= WAITED_OUT_WITHIN);
        self
    }

    pub fn is_over_at(&self, now: DateTime<Utc>) -> bool {
        self.is_over || self.resets_at.is_some_and(|at| at <= now)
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
    fn claude_code_waits_alone_only_for_a_plan_window_that_ends_within_a_day() {
        assert!(limit(Limit::FiveHour, 130).waits_alone);
        assert!(limit(Limit::Weekly, 23 * 60).waits_alone);
        assert!(!limit(Limit::Weekly, 49 * 60).waits_alone);
        assert!(!limit(Limit::Model("Opus".to_owned()), 130).waits_alone);
        assert!(!limit(Limit::Spend, 130).waits_alone);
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
