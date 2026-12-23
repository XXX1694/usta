use ade_core::{AgentStatus, Cause, Limit, ModelChoice, TaskSession, Trouble};
use chrono::{DateTime, Local, TimeZone, Utc};

use super::acts::Case;
use super::when::{countdown, until};

const AFTER_A_RESUME: &str = "Resume it, then Compact turns it into a summary.";
const NOTHING_LOST: &str = "Nothing was said in it yet, so nothing is lost.";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub headline: String,
    pub advice: String,
}

impl Told {
    pub(crate) fn new(headline: impl Into<String>, advice: impl Into<String>) -> Self {
        Self {
            headline: headline.into(),
            advice: advice.into(),
        }
    }
}

pub fn told(trouble: &Trouble, now: DateTime<Utc>) -> Told {
    told_in(trouble, now, &Local)
}

fn told_in<Z: TimeZone>(trouble: &Trouble, now: DateTime<Utc>, zone: &Z) -> Told
where
    Z::Offset: std::fmt::Display,
{
    if trouble.is_over_at(now) {
        return over(trouble, now);
    }
    match &trouble.cause {
        Cause::Limit(limit) => used_up(limit, trouble, now, zone),
        Cause::Overloaded => Told::new(
            "Claude is overloaded right now",
            "Anthropic's servers are busy, it is not your Mac. Wait a minute, then continue.",
        ),
        Cause::ServerFault => Told::new(
            "Claude had a server error",
            "It is on Anthropic's side and usually passes in a minute.",
        ),
        Cause::SignedOut => Told::new(
            "You are not signed in to Claude",
            "Sign in once, then the agent goes on from here.",
        ),
        Cause::SignInExpired => Told::new(
            "Your sign-in to Claude has expired",
            "Sign in again, then the agent goes on from here.",
        ),
        Cause::AccountRefused => Told::new(
            "This account may not use Claude Code",
            "Your organization does not allow it. Sign in with another account or ask your admin.",
        ),
        Cause::AccountOnHold => Told::new(
            "Your Claude account is on hold",
            "Anthropic paused it. The account page says why and how to appeal.",
        ),
        Cause::KeyRefused => Told::new(
            "Claude did not accept your API key",
            "Check the key or the token where you set it, then continue.",
        ),
        Cause::Billing => Told::new(
            "Claude could not charge your account",
            "Check the payment or the credit balance, then continue.",
        ),
        Cause::Offline => Told::new(
            "No connection to Claude",
            "Check the internet, the VPN or the proxy, then continue.",
        ),
        Cause::ModelMissing => Told::new(
            format!("{} is not available to you", model_of(trouble)),
            "Your plan or organization does not include this model.",
        ),
        Cause::ContextFull => Told::new(
            "This conversation got too long for Claude",
            "Compact turns it into a summary, then the agent goes on.",
        ),
        Cause::AnswerTooLong => Told::new(
            "The answer was cut off, it got too long",
            "Continue picks it up where it stopped.",
        ),
        Cause::Refused => Told::new(
            "Claude did not accept this request",
            "Details say why. Change the message and send it again.",
        ),
        Cause::CloudAccess => Told::new(
            "Claude Code has no access to your cloud",
            "Renew your AWS, Google Cloud or Azure sign-in in a terminal, then continue.",
        ),
        Cause::Unknown => Told::new(
            "The agent stopped, and Usta does not know why",
            match trouble.said {
                Some(_) => "Details have the words of Claude Code.",
                None => "Claude Code gave no reason. Its terminal may show more.",
            },
        ),
        Cause::NotInstalled => Told::new(
            "Claude Code is not on this Mac",
            "Usta works with Claude Code by Anthropic. Install it once.",
        ),
        Cause::NotStarted => Told::new(
            "Claude Code did not start",
            match trouble.said {
                Some(_) => "It closed before it was ready. These were its last words:",
                None => "It closed before it was ready and gave no reason.",
            },
        ),
        Cause::FolderMissing => Told::new(
            "The project folder is not there",
            "It was moved, renamed or deleted. Put it back, then start again.",
        ),
        Cause::FolderRefused => Told::new(
            "Claude Code closed, this folder is not trusted",
            "Start again and answer Yes, if you know what is in the folder.",
        ),
        Cause::ConversationGone => Told::new(
            "Claude Code no longer has this conversation",
            "Start again begins a new one. What was said here stays to read.",
        ),
        Cause::Crashed { .. } => Told::new("Claude Code closed with an error", kept(trouble)),
        Cause::Killed { .. } => Told::new("Something stopped Claude Code", kept(trouble)),
        Cause::Cut => Told::new("Usta closed while the agent worked", kept(trouble)),
    }
}

pub fn told_of(trouble: &Trouble, now: DateTime<Utc>, case: Case) -> Told {
    let mut told = told(trouble, now);
    let advice = match &trouble.cause {
        _ if trouble.is_over_at(now) => None,
        Cause::ContextFull if !case.runs && case.returns => Some(AFTER_A_RESUME),
        Cause::Crashed { .. } | Cause::Killed { .. } | Cause::Cut if !case.returns => {
            Some(NOTHING_LOST)
        }
        _ => None,
    };
    if let Some(advice) = advice {
        told.advice = advice.to_owned();
    }
    told
}

fn kept(trouble: &Trouble) -> &'static str {
    if trouble.cut_short {
        "The conversation is saved. Continue starts Claude Code again and goes on."
    } else {
        "The conversation is saved."
    }
}

fn model_of(trouble: &Trouble) -> String {
    let named = trouble.model.as_deref();
    named
        .and_then(ModelChoice::named)
        .map(|model| model.label().to_owned())
        .or_else(|| named.map(str::to_owned))
        .unwrap_or_else(|| "This model".to_owned())
}

fn used_up<Z: TimeZone>(limit: &Limit, trouble: &Trouble, now: DateTime<Utc>, zone: &Z) -> Told
where
    Z::Offset: std::fmt::Display,
{
    let headline = match limit {
        Limit::FiveHour => "Your 5-hour limit is used up".to_owned(),
        Limit::Weekly => "Your weekly limit is used up".to_owned(),
        Limit::Model(model) => format!("Your {model} limit is used up"),
        Limit::Spend => "Your spend limit is reached".to_owned(),
        Limit::Unnamed => "Your usage limit is reached".to_owned(),
    };
    let time = trouble.resets_at.zip(trouble.left(now)).map(|(at, left)| {
        format!(
            "It resets at {}, in {}.",
            until(at, now, zone),
            countdown(left)
        )
    });
    let next = match limit {
        Limit::Model(_) => "Another model may still have room.",
        Limit::Spend => "Raise it in the settings or ask your admin.",
        _ if time.is_some() => "Your messages wait until then.",
        _ => "Claude Code did not say when it resets.",
    };
    Told::new(
        headline,
        match time {
            Some(time) => format!("{time} {next}"),
            None => next.to_owned(),
        },
    )
}

fn over(trouble: &Trouble, now: DateTime<Utc>) -> Told {
    let headline = match &trouble.cause {
        Cause::Limit(Limit::Model(_)) if trouble.resets_at.is_none_or(|at| at > now) => {
            "Another model is chosen"
        }
        Cause::ModelMissing => "Another model is chosen",
        Cause::Limit(_) => "Your limit has reset",
        Cause::Offline => "The connection is back",
        Cause::ContextFull => "The conversation is compacted",
        Cause::NotInstalled => {
            return Told::new("Claude Code is on this Mac now", "Start the session again.");
        }
        cause if cause.needs_an_account() => "You are signed in",
        _ => "This is solved",
    };
    Told::new(headline, "The agent goes on where it stopped.")
}

pub fn line(session: &TaskSession, now: DateTime<Utc>) -> Option<String> {
    line_in(session, now, &Local)
}

fn line_in<Z: TimeZone>(session: &TaskSession, now: DateTime<Utc>, zone: &Z) -> Option<String>
where
    Z::Offset: std::fmt::Display,
{
    let trouble = session.trouble.as_ref()?;
    let shows = matches!(
        session.agent_status,
        AgentStatus::NeedsYou | AgentStatus::Failed
    );
    if !shows {
        return None;
    }
    if trouble.is_over_at(now) {
        return Some(over(trouble, now).headline);
    }
    Some(match (&trouble.cause, trouble.resets_at) {
        (Cause::Limit(Limit::Model(model)), Some(at)) => {
            format!("{model} limit, resets {}", until(at, now, zone))
        }
        (Cause::Limit(_), Some(at)) => format!("Limit, resets {}", until(at, now, zone)),
        (cause, _) => cause.brief().to_owned(),
    })
}

#[cfg(test)]
mod tests;
