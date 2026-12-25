use std::path::PathBuf;

use ade_bridge::phone::{asks_for_consent, linked_since, refusal, said_by_claude, turned_off_in};
use ade_core::{PhoneLack, PhoneNews, TaskSession, time};
use chrono::{DateTime, TimeDelta, Utc};
use tokio::task::spawn_blocking;

pub(super) const LINES: usize = 60;
const ANSWERS_WITHIN: TimeDelta = TimeDelta::seconds(20);
const KNOWN_SOONEST: TimeDelta = TimeDelta::seconds(2);
const CLOCKS_DIFFER_BY: TimeDelta = TimeDelta::seconds(2);

pub(super) struct Look<'a> {
    pub(super) session: &'a TaskSession,
    pub(super) screen: String,
    pub(super) said_before: Option<&'a PhoneLack>,
    pub(super) was_started_without: bool,
}

fn own_folder() -> PathBuf {
    let folder = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|folder| !folder.is_empty());
    let own = || std::env::home_dir().unwrap_or_default().join(".claude");
    folder.map_or_else(own, PathBuf::from)
}

impl Look<'_> {
    pub(super) fn refusal(&self) -> Option<PhoneLack> {
        let file = || turned_off_in(&self.session.project_root, &own_folder());
        let found = refusal(&self.screen, file)?;
        let is_ours = self.was_started_without && found == PhoneLack::ByOrganization;
        Some(match is_ours {
            true => PhoneLack::UntilTheNextStart,
            false => found,
        })
    }

    async fn link_since(&self, since: DateTime<Utc>) -> Option<PhoneNews> {
        let transcript = self.session.transcript.clone()?;
        let found = spawn_blocking(move || linked_since(&transcript, since)).await;
        match found.ok()? {
            Ok(link) => link.map(PhoneNews::Linked),
            Err(error) => {
                tracing::warn!(%error, "the conversation cannot be read for its link");
                None
            }
        }
    }

    pub(super) async fn finds_the_link(&self) -> Option<PhoneNews> {
        self.link_since(DateTime::UNIX_EPOCH).await
    }

    fn news(&self, age: TimeDelta) -> Option<PhoneNews> {
        if asks_for_consent(&self.screen) {
            return Some(PhoneNews::Refused(PhoneLack::Consent));
        }
        let known = self.refusal();
        let is_late = age >= ANSWERS_WITHIN;
        let is_new = known.as_ref() != self.said_before && age >= KNOWN_SOONEST;
        match known {
            Some(lack) if is_late || is_new => Some(PhoneNews::Refused(lack)),
            None if is_late => {
                let said = said_by_claude(&self.screen);
                Some(PhoneNews::Refused(PhoneLack::Unknown(said)))
            }
            _ => None,
        }
    }

    pub(super) async fn after_the_consent(&self) -> Option<PhoneNews> {
        (!asks_for_consent(&self.screen)).then_some(PhoneNews::Asked)
    }
}

pub(super) async fn reads(look: &Look<'_>, since: DateTime<Utc>) -> Option<PhoneNews> {
    let link = look.link_since(since - CLOCKS_DIFFER_BY).await;
    link.or_else(|| look.news(time::now() - since))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAILS: &str = "/remote-control\n  ⎿  Remote Control requires a claude.ai subscription.";

    fn news(screen: &str, seconds: i64, before: Option<&PhoneLack>) -> Option<PhoneNews> {
        let session = TaskSession::new("Totals", "", "/work/shop");
        let look = Look {
            session: &session,
            screen: screen.to_owned(),
            said_before: before,
            was_started_without: false,
        };
        look.news(TimeDelta::seconds(seconds))
    }

    #[test]
    fn twenty_seconds_are_given_and_a_known_word_needs_two() {
        let refused = |lack| Some(PhoneNews::Refused(lack));
        assert_eq!(news("❯ ", 19, None), None);
        let nothing = PhoneLack::Unknown(String::new());
        assert_eq!(news("❯ ", 20, None), refused(nothing));
        assert_eq!(news(FAILS, 1, None), None);
        assert_eq!(news(FAILS, 2, None), refused(PhoneLack::NoPlan));
        let before = Some(&PhoneLack::NoPlan);
        assert_eq!(news(FAILS, 5, before), None, "it stood there before");
        assert_eq!(news(FAILS, 20, before), refused(PhoneLack::NoPlan));
    }

    #[test]
    fn what_usta_turned_off_itself_is_not_blamed_on_anybody() {
        let folder = tempfile::tempdir().unwrap();
        let session = TaskSession::new("Totals", "", folder.path());
        let look = Look {
            session: &session,
            screen: "Remote Control is disabled by your organization's policy (managed setting \
                `disableRemoteControl`)."
                .to_owned(),
            said_before: None,
            was_started_without: true,
        };
        assert_eq!(look.refusal(), Some(PhoneLack::UntilTheNextStart));
    }
}
