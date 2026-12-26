use ade_core::{PhoneLack, PhoneLink, TaskSession};
use chrono::{DateTime, Utc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Beside {
    pub every_session: bool,
    pub on_battery: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stand {
    Off,
    AfterTheTurn,
    AfterTheDraft,
    Connecting,
    On {
        url: Option<String>,
        quiet_since: Option<DateTime<Utc>>,
        beside: Beside,
        is_busy: bool,
    },
    Leaving {
        is_busy: bool,
    },
    Lost,
    Lacking(PhoneLack),
}

impl Stand {
    pub fn of(
        session: &TaskSession,
        known: Option<PhoneLack>,
        (beside, line_is_taken): (Beside, bool),
        now: DateTime<Utc>,
    ) -> Self {
        let (link, is_busy) = (&session.phone.link, session.main_agent_works());
        match (link, known) {
            (PhoneLink::On { .. }, _) if session.phone.wanted == Some(false) => {
                Stand::Leaving { is_busy }
            }
            (PhoneLink::On { url, .. }, _) => Stand::On {
                url: url.clone(),
                quiet_since: link.quiet_since(now),
                beside: Beside {
                    every_session: beside.every_session && session.phone.wanted != Some(true),
                    ..beside
                },
                is_busy,
            },
            (PhoneLink::AfterTheTurn, _) if line_is_taken && !is_busy => Stand::AfterTheDraft,
            (PhoneLink::AfterTheTurn, _) => Stand::AfterTheTurn,
            (PhoneLink::Asked { .. }, _) => Stand::Connecting,
            (_, Some(lack)) => Stand::Lacking(lack),
            (PhoneLink::Refused { lack }, None) => Stand::Lacking(lack.clone()),
            (PhoneLink::Lost { .. }, None) => Stand::Lost,
            (PhoneLink::Off, None) => Stand::Off,
        }
    }

    pub fn is_on(&self) -> bool {
        matches!(self, Stand::On { .. } | Stand::Leaving { .. })
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{AgentStatus, time};
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn what_is_missing_is_told_instead_of_an_invitation_and_never_over_a_link() {
        let now = time::now();
        let mut session = TaskSession::new("Totals", "", "/work/shop");
        let key = || Some(PhoneLack::Key(None));
        let stand = |session: &TaskSession, known| {
            Stand::of(session, known, (Beside::default(), false), now)
        };
        assert_eq!(stand(&session, None), Stand::Off);
        assert_eq!(stand(&session, key()), Stand::Lacking(PhoneLack::Key(None)));
        session.phone.link = PhoneLink::Refused {
            lack: PhoneLack::NoPlan,
        };
        assert_eq!(stand(&session, None), Stand::Lacking(PhoneLack::NoPlan));
        session.phone.link = PhoneLink::On {
            id: None,
            url: None,
            heard_at: now - TimeDelta::minutes(11),
        };
        let on = Stand::On {
            url: None,
            quiet_since: Some(now - TimeDelta::minutes(11)),
            beside: Beside::default(),
            is_busy: false,
        };
        assert_eq!(stand(&session, key()), on);
    }

    #[test]
    fn a_wish_that_waits_says_what_it_waits_for() {
        let mut session = TaskSession::new("Totals", "", "/work/shop");
        session.phone.link = PhoneLink::AfterTheTurn;
        let stand = |session: &TaskSession, line_is_taken| {
            let beside = (Beside::default(), line_is_taken);
            Stand::of(session, None, beside, time::now())
        };
        session.agent_status = AgentStatus::Working;
        assert_eq!(stand(&session, true), Stand::AfterTheTurn);
        session.agent_status = AgentStatus::Idle;
        assert_eq!(stand(&session, false), Stand::AfterTheTurn);
        assert_eq!(stand(&session, true), Stand::AfterTheDraft);
    }
}
