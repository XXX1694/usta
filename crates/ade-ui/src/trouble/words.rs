use ade_core::{AgentStatus, Cause, Limit, ModelChoice, TaskSession, Trouble};
use ade_words as say;
use chrono::{DateTime, Local, TimeZone, Utc};

use super::acts::Case;
use super::when::{countdown, until};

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
            say::trouble::claude_is_overloaded_right(),
            say::trouble::anthropics_servers_are_busy(),
        ),
        Cause::ServerFault => Told::new(
            say::trouble::claude_had_server_error(),
            say::trouble::it_is_on_anthropics(),
        ),
        Cause::SignedOut => Told::new(
            say::trouble::you_are_not_signed(),
            say::trouble::sign_in_once_then(),
        ),
        Cause::SignInExpired => Told::new(
            say::trouble::your_sign_in_to(),
            say::trouble::sign_in_again_then(),
        ),
        Cause::AccountRefused => Told::new(
            say::trouble::this_account_may_not(),
            say::trouble::your_organization_does_not(),
        ),
        Cause::AccountOnHold => Told::new(
            say::trouble::your_claude_account_is(),
            say::trouble::anthropic_paused_it_account(),
        ),
        Cause::KeyRefused => Told::new(
            say::trouble::claude_did_not_accept(),
            say::trouble::check_key_or_token(),
        ),
        Cause::Billing => Told::new(
            say::trouble::claude_could_not_charge(),
            say::trouble::check_payment_or_credit(),
        ),
        Cause::Offline => Told::new(
            say::trouble::no_connection_to_claude(),
            say::trouble::check_internet_vpn_or(),
        ),
        Cause::ModelMissing => Told::new(
            say::trouble::model_not_available(model_of(trouble)),
            say::trouble::your_plan_or_organization(),
        ),
        Cause::ContextFull => Told::new(
            say::trouble::this_conversation_got_too(),
            say::trouble::compact_turns_it_into(),
        ),
        Cause::AnswerTooLong => Told::new(
            say::trouble::answer_was_cut_off(),
            say::trouble::continue_picks_it_up(),
        ),
        Cause::Refused => Told::new(
            say::trouble::claude_did_not_accept_this(),
            say::trouble::details_say_why_change(),
        ),
        Cause::CloudAccess => Told::new(
            say::trouble::claude_code_has_no(),
            say::trouble::renew_your_aws_google(),
        ),
        Cause::Unknown => Told::new(
            say::trouble::agent_stopped_and_usta(),
            match trouble.said {
                Some(_) => say::trouble::details_have_words_of(),
                None => say::trouble::claude_code_gave_no(),
            },
        ),
        Cause::RanUnasked => Told::new(
            say::trouble::agent_ran_without_asking(),
            say::trouble::usta_stopped_it_afterwards(),
        ),
        Cause::RanAnother => Told::new(
            say::trouble::agent_ran_something_else(),
            say::trouble::usta_stopped_it_afterwards(),
        ),
        Cause::OwnLimit => Told::new(
            say::trouble::agent_reached_its_own_limit(),
            say::trouble::continue_picks_it_up(),
        ),
        Cause::NotInstalled => Told::new(
            say::trouble::claude_code_is_not(),
            say::trouble::usta_works_with_claude(),
        ),
        Cause::NotStarted => Told::new(
            say::trouble::claude_code_did_not(),
            match trouble.said {
                Some(_) => say::trouble::it_closed_before_it(),
                None => say::trouble::it_closed_before_it_was(),
            },
        ),
        Cause::FolderMissing => Told::new(
            say::trouble::project_folder_is_not(),
            say::trouble::it_was_moved_renamed(),
        ),
        Cause::FolderRefused => Told::new(
            say::trouble::claude_code_closed_this(),
            say::trouble::start_again_and_answer(),
        ),
        Cause::ConversationGone => Told::new(
            say::trouble::claude_code_no_longer(),
            say::trouble::start_again_begins_new(),
        ),
        Cause::Crashed { .. } => Told::new(say::trouble::claude_code_closed_with(), kept(trouble)),
        Cause::Killed { .. } => {
            Told::new(say::trouble::something_stopped_claude_code(), kept(trouble))
        }
        Cause::Cut => Told::new(say::trouble::usta_closed_while_agent(), kept(trouble)),
        Cause::Guest(guest) => Told::new(guest.told().say(), kept(trouble)),
    }
}

pub fn told_of(trouble: &Trouble, now: DateTime<Utc>, case: Case) -> Told {
    let mut told = told(trouble, now);
    let advice = match &trouble.cause {
        _ if trouble.is_over_at(now) => None,
        Cause::ContextFull if !case.runs && case.returns => {
            Some(say::trouble::resume_it_then_compact())
        }
        Cause::Crashed { .. } | Cause::Killed { .. } | Cause::Cut if !case.returns => {
            Some(say::trouble::nothing_was_said_in())
        }
        _ => None,
    };
    if let Some(advice) = advice {
        told.advice = advice.to_owned();
    }
    told
}

pub(super) fn kept(trouble: &Trouble) -> &'static str {
    if trouble.cut_short {
        say::trouble::conversation_is_saved_continue()
    } else {
        say::trouble::conversation_is_saved()
    }
}

fn model_of(trouble: &Trouble) -> String {
    let named = trouble.model.as_deref();
    named
        .and_then(ModelChoice::named)
        .map(|model| model.label().to_owned())
        .or_else(|| named.map(str::to_owned))
        .unwrap_or_else(|| say::trouble::this_model().to_owned())
}

fn used_up<Z: TimeZone>(limit: &Limit, trouble: &Trouble, now: DateTime<Utc>, zone: &Z) -> Told
where
    Z::Offset: std::fmt::Display,
{
    let headline = match limit {
        Limit::FiveHour => say::trouble::your_5_hour_limit().to_owned(),
        Limit::Weekly => say::trouble::your_weekly_limit_is().to_owned(),
        Limit::Model(model) => say::trouble::model_limit_used_up(model),
        Limit::Spend => say::trouble::your_spend_limit_is().to_owned(),
        Limit::Unnamed => say::trouble::your_usage_limit_is().to_owned(),
    };
    let time = trouble
        .resets_at
        .zip(trouble.left(now))
        .map(|(at, left)| say::trouble::resets_at(until(at, now, zone), countdown(left)));
    let next = match limit {
        Limit::Model(_) => say::trouble::another_model_may_still(),
        Limit::Spend => say::trouble::raise_it_in_settings(),
        _ if time.is_some() => say::trouble::your_messages_wait_until(),
        _ => say::trouble::claude_code_did_not_say(),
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
            say::trouble::another_model_is_chosen()
        }
        Cause::ModelMissing => say::trouble::another_model_is_chosen(),
        Cause::Limit(_) => say::trouble::your_limit_has_reset(),
        Cause::Offline => say::trouble::connection_is_back(),
        Cause::ContextFull => say::trouble::conversation_is_compacted(),
        Cause::NotInstalled => {
            return Told::new(
                say::trouble::claude_code_is_on(),
                say::trouble::start_session_again(),
            );
        }
        cause if cause.needs_an_account() => say::trouble::you_are_signed_in(),
        _ => say::trouble::this_is_solved(),
    };
    Told::new(headline, say::trouble::agent_goes_on_where())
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
            say::trouble::model_limit_resets(model, until(at, now, zone))
        }
        (Cause::Limit(_), Some(at)) => say::trouble::limit_resets(until(at, now, zone)),
        (cause, _) => cause.said(),
    })
}

#[cfg(test)]
mod tests;
