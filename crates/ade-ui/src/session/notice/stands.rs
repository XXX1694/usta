use std::time::Duration;

use ade_bridge::{Greeting, Health};
use ade_core::{AgentKind, AgentStatus, Cause, Limit, TaskSession, TimelineItem, Trouble, time};
use ade_project::Ground;
use ade_words as say;
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::App;
use gpui_kit::assets::IconName;

use super::guests::{guest_of, line_of, stands_of};
use crate::cockpit::{Cockpit, Link, Standing, nothing_was_said};
use crate::trouble::{Act, Acts, Case, Told, acts, countdown, told_of};

const NEWS_DUE: TimeDelta = TimeDelta::minutes(3);

#[derive(Clone, Debug, PartialEq)]
pub(in crate::session) struct Stands {
    pub told: Told,
    pub acts: Acts,
    pub sign: IconName,
    pub waits: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(in crate::session) enum Line {
    Starting,
    AgentStarts,
    StillStarting(Duration),
    Ended,
    StaysToRead,
    NeverBegun,
    Taken,
    Gone,
}

impl Stands {
    fn asks(headline: impl Into<String>, advice: impl Into<String>, acts: Acts) -> Self {
        Self {
            told: Told::new(headline, advice),
            acts,
            sign: IconName::MessageCircleQuestionMark,
            waits: true,
        }
    }

    fn of(trouble: &Trouble, case: Case, now: DateTime<Utc>) -> Self {
        let acts = acts(trouble, now, case);
        Self {
            told: told_of(trouble, now, case),
            waits: !acts.rests,
            acts,
            sign: sign(trouble, now),
        }
    }
}

pub(crate) fn sign(trouble: &Trouble, now: DateTime<Utc>) -> IconName {
    if trouble.is_over_at(now) {
        return IconName::RotateCcw;
    }
    match &trouble.cause {
        Cause::Limit(Limit::Spend) | Cause::Billing => IconName::CreditCard,
        Cause::KeyRefused => IconName::KeyRound,
        Cause::Limit(_) => IconName::Hourglass,
        Cause::Overloaded | Cause::ServerFault => IconName::ServerCrash,
        Cause::SignedOut | Cause::SignInExpired | Cause::AccountRefused => IconName::LogIn,
        Cause::AccountOnHold => IconName::UserX,
        Cause::Offline => IconName::WifiOff,
        Cause::ModelMissing => IconName::Cpu,
        Cause::ContextFull => IconName::Layers,
        Cause::AnswerTooLong => IconName::Scissors,
        Cause::Refused => IconName::Ban,
        Cause::CloudAccess => IconName::CloudOff,
        Cause::NotInstalled => IconName::Download,
        Cause::FolderMissing | Cause::FolderRefused => IconName::FolderX,
        Cause::ConversationGone => IconName::MessageSquareOff,
        Cause::NotStarted
        | Cause::Crashed { .. }
        | Cause::Killed { .. }
        | Cause::Cut
        | Cause::Guest(_) => IconName::PowerOff,
        Cause::Unknown | Cause::RanUnasked | Cause::RanAnother => IconName::TriangleAlert,
        Cause::OwnLimit => IconName::Hourglass,
    }
}

pub(in crate::session) fn stands(
    cockpit: &Cockpit,
    session: &TaskSession,
    cx: &App,
) -> Option<Stands> {
    if let Some(guest) = guest_of(session) {
        return stands_of(cockpit, session, guest);
    }
    if session.agent != AgentKind::Claude || cockpit.has_open_card(session.id) {
        return None;
    }
    let runs = cockpit
        .terminals()
        .read(cx)
        .running_agent(session.id, cx)
        .is_some();
    let link = cockpit.agent_link(session);
    if runs && link != Link::Heard {
        let is_open = cockpit.sees_the_agent(session.id, cx);
        return at_the_start(cockpit, session, link, is_open);
    }
    if runs && cockpit.asks_in_the_terminal(session.id) {
        return Some(question(session));
    }
    let now = time::now();
    if session.agent_status == AgentStatus::Working {
        return without_news(cockpit, session, now).filter(|_| runs);
    }
    if runs && cockpit.unanswered(session.id).is_some() {
        return Some(not_taken(cockpit.can_send_again(session.id)));
    }
    if let Some(trouble) = &session.trouble {
        let case = Case {
            runs,
            returns: cockpit.returns(session.id),
            has_a_terminal: cockpit.terminals().read(cx).agent(session.id).is_some(),
            pays_by_key: cockpit.pays_by_key(),
        };
        return Some(Stands::of(trouble, case, now));
    }
    if !runs {
        return None;
    }
    cockpit.is_signed_out(session).then(|| signed_out(now))
}

fn not_taken(was_seen: bool) -> Stands {
    let looking = Acts::only(Act::ShowTerminal);
    Stands::asks(
        say::session::claude_code_did_not(),
        say::session::it_may_be_asking(),
        match was_seen {
            true => looking.and(Act::SendAgain),
            false => looking,
        },
    )
}

fn question(session: &TaskSession) -> Stands {
    let asks = session
        .attention_said()
        .filter(|_| session.asks_in_its_terminal())
        .unwrap_or_else(|| say::session::your_messages_wait_until().to_owned());
    Stands::asks(
        say::session::claude_code_asks_something(),
        asks,
        Acts::only(Act::AnswerThere),
    )
}

fn signed_out(now: DateTime<Utc>) -> Stands {
    let case = Case {
        runs: true,
        ..Case::default()
    };
    Stands::of(&Trouble::new(Cause::SignedOut), case, now)
}

pub(in crate::session) fn waits_for_the_terminal(
    cockpit: &Cockpit,
    session: &TaskSession,
    cx: &App,
) -> bool {
    cockpit.send_block_for(session.id, cx).is_some()
        && stands(cockpit, session, cx)
            .and_then(|stands| stands.acts.main)
            .is_some_and(Act::leads_to_the_terminal)
}

pub(crate) fn greeted(greeting: Greeting, is_open: bool) -> Told {
    let (headline, advice) = match (greeting, is_open) {
        (Greeting::FirstSetup, false) => (
            say::session::claude_code_has_few(),
            say::session::it_asks_in_its(),
        ),
        (Greeting::FirstSetup, true) => (
            say::session::claude_code_sets_itself(),
            say::session::its_look_changes_nothing(),
        ),
        (Greeting::Trust, false) => (
            say::session::claude_code_asks_if(),
            say::session::it_may_read_change(),
        ),
        (Greeting::Trust, true) => (
            say::session::do_you_trust_this(),
            say::session::go_to_yes_with(),
        ),
    };
    Told::new(headline, advice)
}

fn at_the_start(
    cockpit: &Cockpit,
    session: &TaskSession,
    link: Link,
    is_open: bool,
) -> Option<Stands> {
    let health = session
        .project_id
        .and_then(|project| cockpit.hook_health(project));
    let ground = session
        .project_id
        .and_then(|project| cockpit.ground_of(project));
    let stays_out = session
        .project_id
        .is_some_and(|project| cockpit.was_taken_out_of(project));
    let brings_them_along = stays_out || ground.is_some_and(Ground::leaves_the_settings_alone);
    let health = health.filter(|_| !brings_them_along);
    if let Some(health @ (Health::Missing | Health::Outdated | Health::Unreadable)) = health {
        let fault = session
            .project_id
            .and_then(|project| cockpit.fault_of_project(project))
            .filter(|fault| fault.waits);
        return Some(match (fault, health) {
            (Some(fault), _) => Stands::asks(
                fault.headline(),
                fault.advice(),
                Acts::only(fault.answer().map_or(Act::ShowTerminal, Act::Repair)),
            ),
            (None, Health::Unreadable) => Stands::asks(
                say::session::usta_cannot_hear_claude(),
                say::session::fix_claude_settings_local(),
                Acts::only(Act::ShowTerminal),
            ),
            (None, _) => Stands::asks(
                say::session::usta_cannot_hear_claude(),
                say::session::its_hooks_are_missing(),
                Acts::only(Act::InstallHooks),
            ),
        });
    }
    if cockpit.is_signed_out(session) && link != Link::Starting {
        return Some(signed_out(time::now()));
    }
    match link {
        Link::Heard | Link::Starting | Link::Slow => None,
        Link::Greets(greeting) => {
            let Told { headline, advice } = greeted(greeting, is_open);
            Some(Stands::asks(
                &headline,
                advice,
                Acts::only(Act::AnswerThere),
            ))
        }
        Link::Silent => Some(Stands {
            sign: IconName::TriangleAlert,
            ..Stands::asks(
                say::session::claude_code_has_not(),
                say::session::usta_does_not_know(),
                Acts::only(Act::ShowTerminal).and(Act::StartAgain),
            )
        }),
    }
}

pub(super) fn news_due(session: &TaskSession) -> Option<DateTime<Utc>> {
    session
        .heard_at
        .filter(|_| session.main_agent_works())
        .map(|heard| heard + NEWS_DUE)
}

fn without_news(cockpit: &Cockpit, session: &TaskSession, now: DateTime<Utc>) -> Option<Stands> {
    news_due(session).filter(|due| *due <= now)?;
    let quiet = now - session.heard_at?;
    let runs_a_step = cockpit
        .state()
        .timeline(session.id)
        .is_some_and(|timeline| {
            timeline.items().iter().rev().any(|item| match item {
                TimelineItem::Row(row) => row.is_running(),
                TimelineItem::Subagent(crew) => crew.ended_at().is_none(),
                _ => false,
            })
        });
    (!runs_a_step).then(|| Stands {
        sign: IconName::TriangleAlert,
        ..Stands::asks(
            say::session::no_news_from_claude(),
            say::session::nothing_for(countdown(quiet)),
            Acts::only(Act::ShowTerminal),
        )
    })
}

pub(in crate::session) fn line(cockpit: &Cockpit, session: &TaskSession, cx: &App) -> Option<Line> {
    if guest_of(session).is_some() {
        return line_of(cockpit, session);
    }
    if session.agent != AgentKind::Claude {
        return None;
    }
    if cockpit.has_agent(session.id, cx) {
        return match cockpit.agent_link(session) {
            Link::Starting => Some(Line::Starting),
            Link::Slow => {
                let since = cockpit.started_at(session.id)?;
                let spent = (time::now() - since).to_std().unwrap_or_default();
                Some(Line::StillStarting(spent))
            }
            _ => None,
        };
    }
    if session.is_active() {
        return None;
    }
    match cockpit.slot_standing(session) {
        Some(Standing::Taken) => Some(Line::Taken),
        Some(Standing::Gone) => Some(Line::Gone),
        _ if session.was_let_go() => None,
        _ if nothing_was_said(session) => Some(Line::NeverBegun),
        _ if cockpit.can_resume(session.id, cx) => Some(Line::Ended),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONGEST_HEADLINE: usize = 48;
    const LONGEST_ADVICE: usize = 90;

    #[test]
    fn a_question_at_the_start_is_short_and_says_what_enter_does_once_it_is_open() {
        for greeting in [Greeting::FirstSetup, Greeting::Trust] {
            let [closed, open] = [false, true].map(|is_open| greeted(greeting, is_open));
            assert_ne!(closed.advice, open.advice);
            assert!(!closed.headline.contains("two"), "nobody counted them");
            assert!(open.advice.contains("Enter"));
            for told in [closed, open] {
                assert!(told.headline.chars().count() <= LONGEST_HEADLINE);
                assert!(told.advice.chars().count() <= LONGEST_ADVICE);
            }
        }
    }
}
