use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use super::PhoneLack;

const GOES_QUIET_AFTER: TimeDelta = TimeDelta::minutes(10);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum PhoneLink {
    #[default]
    Off,
    AfterTheTurn,
    Asked {
        since: DateTime<Utc>,
    },
    On {
        id: Option<String>,
        url: Option<String>,
        heard_at: DateTime<Utc>,
    },
    Lost {
        at: DateTime<Utc>,
    },
    Refused {
        lack: PhoneLack,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnThePhone {
    #[serde(default)]
    pub link: PhoneLink,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wanted: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lost_at: Option<DateTime<Utc>>,
}

impl OnThePhone {
    pub fn is_nothing(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "phone", content = "of", rename_all = "snake_case")]
pub enum PhoneNews {
    Wanted,
    NotWanted,
    Asked,
    Left,
    Linked(String),
    Refused(PhoneLack),
}

impl PhoneNews {
    pub fn is_a_wish(&self) -> bool {
        matches!(self, PhoneNews::Wanted | PhoneNews::NotWanted)
    }
}

impl PhoneLink {
    pub fn is_on(&self) -> bool {
        matches!(self, PhoneLink::On { .. })
    }

    pub fn is_awaited(&self) -> bool {
        matches!(self, PhoneLink::AfterTheTurn | PhoneLink::Asked { .. })
    }

    pub fn url(&self) -> Option<&str> {
        match self {
            PhoneLink::On { url, .. } => url.as_deref(),
            _ => None,
        }
    }

    pub fn quiet_since(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        match self {
            PhoneLink::On { heard_at, .. } if now - *heard_at >= GOES_QUIET_AFTER => {
                Some(*heard_at)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time;

    #[test]
    fn a_link_nobody_heard_for_ten_minutes_is_quiet_and_still_there() {
        let now = time::now();
        let heard = |minutes| PhoneLink::On {
            id: None,
            url: None,
            heard_at: now - TimeDelta::minutes(minutes),
        };
        assert_eq!(heard(9).quiet_since(now), None);
        let quiet = heard(10);
        assert_eq!(quiet.quiet_since(now), Some(now - TimeDelta::minutes(10)));
        assert!(quiet.is_on());
        assert_eq!(PhoneLink::Lost { at: now }.quiet_since(now), None);
    }

    #[test]
    fn a_link_and_its_news_are_the_same_after_a_letter() {
        let now = time::now();
        let refused = PhoneLink::Refused {
            lack: PhoneLack::Old("2.1.310".to_owned()),
        };
        for link in [
            PhoneLink::Off,
            PhoneLink::AfterTheTurn,
            PhoneLink::Asked { since: now },
            refused,
        ] {
            let told = serde_json::to_string(&link).unwrap();
            assert_eq!(serde_json::from_str::<PhoneLink>(&told).unwrap(), link);
        }
        for news in [
            PhoneNews::Wanted,
            PhoneNews::Left,
            PhoneNews::Linked("https://claude.ai/code/session_1".to_owned()),
            PhoneNews::Refused(PhoneLack::Key(Some("ANTHROPIC_API_KEY".to_owned()))),
        ] {
            let told = serde_json::to_string(&news).unwrap();
            assert_eq!(serde_json::from_str::<PhoneNews>(&told).unwrap(), news);
        }
    }
}
