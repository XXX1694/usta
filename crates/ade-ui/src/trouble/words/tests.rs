use chrono::{FixedOffset, TimeDelta};

use super::*;

fn now() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-23T13:10:00+05:00")
        .unwrap()
        .with_timezone(&Utc)
}

fn zone() -> FixedOffset {
    FixedOffset::east_opt(5 * 3600).unwrap()
}

fn trouble(cause: Cause) -> Trouble {
    let mut trouble = Trouble::new(cause).cutting_short(true);
    trouble.since = now();
    trouble
}

fn every() -> Vec<Cause> {
    vec![
        Cause::Limit(Limit::FiveHour),
        Cause::Limit(Limit::Weekly),
        Cause::Limit(Limit::Model("Opus".to_owned())),
        Cause::Limit(Limit::Spend),
        Cause::Limit(Limit::Unnamed),
        Cause::Overloaded,
        Cause::ServerFault,
        Cause::SignedOut,
        Cause::SignInExpired,
        Cause::AccountRefused,
        Cause::AccountOnHold,
        Cause::KeyRefused,
        Cause::Billing,
        Cause::Offline,
        Cause::ModelMissing,
        Cause::ContextFull,
        Cause::AnswerTooLong,
        Cause::Refused,
        Cause::CloudAccess,
        Cause::Unknown,
        Cause::NotInstalled,
        Cause::NotStarted,
        Cause::FolderMissing,
        Cause::FolderRefused,
        Cause::ConversationGone,
        Cause::Crashed { code: 137 },
        Cause::Killed { signal: Some(9) },
        Cause::Cut,
    ]
}

#[test]
fn no_two_causes_share_their_words_and_none_shows_a_code() {
    for tongue in say::Tongue::ALL {
        let _here = say::here(tongue);
        every_cause_has_words_of_its_own();
    }
}

fn every_cause_has_words_of_its_own() {
    let mut seen = std::collections::HashSet::new();
    for cause in every() {
        let named = trouble(cause.clone()).with_code("rate_limit");
        let told = told_in(&named, now(), &zone());
        assert!(seen.insert(told.headline.clone()), "{cause:?}: {told:?}");
        assert!(!told.advice.is_empty(), "{cause:?}");
        let words = format!("{} {} {}", told.headline, told.advice, cause.brief());
        assert!(!words.contains('_'), "{words}");
        assert!(
            !words.contains("137") && !words.contains("signal"),
            "{words}"
        );
        assert!(told.headline.chars().count() <= 48, "{}", told.headline);
        assert!(told.advice.chars().count() <= 90, "{}", told.advice);
        assert!(cause.brief().chars().count() <= 32, "{}", cause.brief());
    }
}

#[test]
fn a_model_that_nobody_named_is_called_a_model_once() {
    for tongue in say::Tongue::ALL {
        let _here = say::here(tongue);
        let told = told_in(&trouble(Cause::ModelMissing), now(), &zone());
        let headline = told.headline.to_lowercase();
        let named = ["model", "модел"].map(|word| headline.matches(word).count());
        assert_eq!(named.iter().sum::<usize>(), 1, "{headline}");
    }
}

#[test]
fn a_limit_says_when_it_resets_and_promises_nothing() {
    let soon =
        trouble(Cause::Limit(Limit::FiveHour)).resetting(Some(now() + TimeDelta::minutes(155)));
    assert_eq!(
        told_in(&soon, now(), &zone()).advice,
        "It resets at 15:45, in 2 h 35 min. Your messages wait until then."
    );
    let far = trouble(Cause::Limit(Limit::Weekly)).resetting(Some(now() + TimeDelta::days(5)));
    assert_eq!(
        told_in(&far, now(), &zone()).advice,
        "It resets at 13:10 on Monday, in 5 days. Your messages wait until then."
    );
    let untold = trouble(Cause::Limit(Limit::FiveHour));
    assert_eq!(
        told_in(&untold, now(), &zone()).advice,
        "Claude Code did not say when it resets."
    );
}

#[test]
fn what_passed_says_so() {
    let limit =
        trouble(Cause::Limit(Limit::FiveHour)).resetting(Some(now() + TimeDelta::minutes(5)));
    let later = now() + TimeDelta::minutes(5);
    assert_eq!(
        told_in(&limit, later, &zone()).headline,
        "Your limit has reset"
    );
    for (cause, headline) in [
        (Cause::SignedOut, "You are signed in"),
        (Cause::Offline, "The connection is back"),
        (Cause::ContextFull, "The conversation is compacted"),
        (Cause::ModelMissing, "Another model is chosen"),
        (
            Cause::Limit(Limit::Model("Opus".to_owned())),
            "Another model is chosen",
        ),
    ] {
        let mut passed = trouble(cause);
        passed.is_over = true;
        assert_eq!(told_in(&passed, now(), &zone()).headline, headline);
    }
}

#[test]
fn a_model_is_called_by_its_name() {
    let missing = trouble(Cause::ModelMissing).with_model(Some("claude-opus-5-6".to_owned()));
    let headline = told_in(&missing, now(), &zone()).headline;
    assert_eq!(headline, "Opus is not available to you");
}

#[test]
fn a_list_says_the_trouble_in_one_short_line() {
    let mut session = TaskSession::new("Totals", "", "/work");
    assert_eq!(line_in(&session, now(), &zone()), None);
    session.agent_status = AgentStatus::NeedsYou;
    session.trouble = Some(
        trouble(Cause::Limit(Limit::FiveHour)).resetting(Some(now() + TimeDelta::minutes(155))),
    );
    let said = line_in(&session, now(), &zone());
    assert_eq!(said.as_deref(), Some("Limit, resets 15:45"));
    session.agent_status = AgentStatus::Working;
    assert_eq!(line_in(&session, now(), &zone()), None);
}
