use std::path::Path;

use ade_core::{Cause, Limit, PlanUsage, Trouble};
use chrono::{DateTime, Local, Utc};
use serde_json::Value;

use crate::reset::told_reset;

pub const RAN_UNASKED: &str = "ran_unasked";
pub const RAN_ANOTHER: &str = "ran_another";
const LONGEST: usize = 2_000;
const LOCAL_ZONE: &str = "/etc/localtime";
const ZONES: &str = "zoneinfo/";

const CONTEXT: [&str; 4] = [
    "prompt is too long",
    "context limit reached",
    "could not compact",
    "exceeds the context",
];
const OFFLINE: [&str; 22] = [
    "unable to connect",
    "connection refused",
    "can't reach the api",
    "no internet route",
    "connection dropped",
    "connection lost",
    "connection closed",
    "connection error",
    "through your proxy",
    "proxy refused",
    "socket is closed",
    "ssl certificate",
    "local issuer certificate",
    "request timed out",
    "fetch failed",
    "econnrefused",
    "econnreset",
    "enotfound",
    "etimedout",
    "ehostunreach",
    "enetunreach",
    "enetdown",
];
const OVERLOADED: [&str; 4] = [
    "529",
    "overloaded",
    "experiencing high load",
    "temporarily limiting requests",
];
const SERVER: [&str; 6] = [
    "internal server error",
    "server error",
    "no response from api",
    "stalled mid-stream",
    "idle timeout",
    "stream was malformed",
];
const MODEL: [&str; 7] = [
    "issue with the selected model",
    "not a recognized model",
    "couldn't confirm model",
    "is not available with the",
    "restricts model selection",
    "restricted by your organization's settings",
    "1m context is turned off",
];
const SPEND: [&str; 6] = [
    "spend limit",
    "shared budget",
    "group's budget",
    "individual usage limit",
    "monthly usage limit",
    "team's usage limit",
];
const BILLING: [&str; 3] = [
    "credit balance is too low",
    "usage credits",
    "out of extra usage",
];
const EXPIRED: [&str; 4] = [
    "login expired",
    "token revoked",
    "token has expired",
    "401 invalid",
];
const KEY: [&str; 6] = [
    "invalid api key",
    "invalid x-api-key",
    "external api key",
    "external auth token",
    "apikeyhelper",
    "resolve authentication method",
];
const REFUSED: [&str; 2] = [
    "organization has been disabled",
    "disabled api key authentication",
];
const CLOUD: [&str; 4] = [
    "aws credentials",
    "google cloud credentials",
    "azure credentials",
    "cloud credentials",
];
const FAMILIES: [&str; 4] = ["Opus", "Sonnet", "Haiku", "Fable"];

pub(crate) struct Failure<'a> {
    pub code: &'a Value,
    pub details: &'a Value,
    pub said: Option<&'a str>,
}

impl Failure<'_> {
    pub(crate) fn words(&self) -> Option<String> {
        let details = told(self.details);
        let said = self.said.map(str::trim).filter(|said| !said.is_empty());
        let mut words = said.map(str::to_owned).unwrap_or_default();
        if let Some(details) = details.filter(|details| !words.contains(details.as_str())) {
            if !words.is_empty() {
                words.push('\n');
            }
            words.push_str(&details);
        }
        (!words.is_empty()).then(|| words.chars().take(LONGEST).collect())
    }

    pub(crate) fn understood(
        &self,
        model: Option<&str>,
        plan: Option<PlanUsage>,
        now: DateTime<Utc>,
    ) -> Trouble {
        let code = told(self.code);
        let words = self.words().unwrap_or_default();
        let cause = cause(code.as_deref().unwrap_or_default(), &words);
        let resets_at = match &cause {
            Cause::Limit(limit) => reset_of(limit, plan, now).or_else(|| {
                let zone = std::fs::read_link(LOCAL_ZONE).ok();
                told_reset(&words, now, &Local, zone.as_deref().and_then(zone_name))
            }),
            _ => None,
        };
        let mut trouble = Trouble::new(cause)
            .with_model(model.map(str::to_owned))
            .with_words(words)
            .cutting_short(true);
        trouble.code = code;
        trouble.since = now;
        trouble.resetting(resets_at)
    }
}

fn told(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
        other => Some(other.to_string()),
    }
}

fn zone_name(link: &Path) -> Option<&str> {
    link.to_str()?
        .split_once(ZONES)
        .map(|(_, name)| name)
        .filter(|name| !name.is_empty())
}

fn reset_of(limit: &Limit, plan: Option<PlanUsage>, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let plan = plan?;
    let at = match limit {
        Limit::FiveHour => plan.five_hour_resets_at,
        Limit::Weekly => plan.weekly_resets_at,
        _ => None,
    };
    at.filter(|at| *at > now)
}

fn cause(code: &str, said: &str) -> Cause {
    let words = said.to_lowercase();
    let says = |known: &[&str]| known.iter().any(|known| words.contains(known));
    let is_a_command = matches!(code, RAN_UNASKED | RAN_ANOTHER);
    if !is_a_command && says(&CONTEXT) {
        return Cause::ContextFull;
    }
    match code {
        "rate_limit" => {
            if says(&OVERLOADED) {
                Cause::Overloaded
            } else {
                limit(said, &words).unwrap_or(Cause::Limit(Limit::Unnamed))
            }
        }
        "authentication_failed" => {
            if says(&REFUSED) {
                Cause::AccountRefused
            } else if says(&CLOUD) {
                Cause::CloudAccess
            } else if says(&KEY) {
                Cause::KeyRefused
            } else if says(&EXPIRED) {
                Cause::SignInExpired
            } else {
                Cause::SignedOut
            }
        }
        "oauth_org_not_allowed" => Cause::AccountRefused,
        "account_on_hold" => Cause::AccountOnHold,
        "billing_error" => limit(said, &words).unwrap_or(Cause::Billing),
        "model_not_found" => Cause::ModelMissing,
        "max_output_tokens" => Cause::AnswerTooLong,
        RAN_UNASKED => Cause::RanUnasked,
        RAN_ANOTHER => Cause::RanAnother,
        "max_turn_requests" => Cause::OwnLimit,
        "cloud_credential_error" => Cause::CloudAccess,
        "invalid_request" if says(&MODEL) => Cause::ModelMissing,
        "invalid_request" => Cause::Refused,
        "server_error" => by_words(said, &words).unwrap_or(Cause::ServerFault),
        _ => by_words(said, &words).unwrap_or(Cause::Unknown),
    }
}

fn by_words(said: &str, words: &str) -> Option<Cause> {
    let says = |known: &[&str]| known.iter().any(|known| words.contains(known));
    if says(&OVERLOADED) {
        Some(Cause::Overloaded)
    } else if says(&OFFLINE) {
        Some(Cause::Offline)
    } else if says(&MODEL) {
        Some(Cause::ModelMissing)
    } else if says(&KEY) {
        Some(Cause::KeyRefused)
    } else if says(&EXPIRED) {
        Some(Cause::SignInExpired)
    } else if words.contains("not logged in") {
        Some(Cause::SignedOut)
    } else if let Some(limit) = limit(said, words) {
        Some(limit)
    } else {
        says(&SERVER).then_some(Cause::ServerFault)
    }
}

fn limit(said: &str, words: &str) -> Option<Cause> {
    let says = |known: &[&str]| known.iter().any(|known| words.contains(known));
    if says(&SPEND) {
        return Some(Cause::Limit(Limit::Spend));
    }
    let family = FAMILIES
        .into_iter()
        .find(|family| said.contains(&format!("{family} limit")));
    if let Some(family) = family {
        return Some(Cause::Limit(Limit::Model(family.to_owned())));
    }
    if words.contains("session limit") || words.contains("5-hour limit") {
        Some(Cause::Limit(Limit::FiveHour))
    } else if words.contains("weekly limit") {
        Some(Cause::Limit(Limit::Weekly))
    } else if says(&BILLING) {
        Some(Cause::Billing)
    } else {
        (words.contains("usage limit") || words.contains("hit your limit"))
            .then_some(Cause::Limit(Limit::Unnamed))
    }
}

#[cfg(test)]
mod tests;
