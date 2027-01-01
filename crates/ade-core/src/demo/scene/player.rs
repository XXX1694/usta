use std::time::Duration;

use chrono::{DateTime, Utc};

use super::beat::{Call, Cue, Move, Night, Role, Shows, Telling, Who};
use super::minute_night;
use super::teller::Teller;
use super::tongue::{in_the_tongue, line};
use crate::bus::BusEvent;
use crate::demo::script::Step;
use crate::ids::{EventId, SessionId};
use crate::reply::UserReply;
use crate::session::{AgentStatus, PermissionMode};
use crate::time;
use crate::trace::{PermissionDecision, TracePayload};

const BACK_TO_WORK: &str = "Carrying on with the answer";
const READING: &str = "Reading the message";
const REFUSED: &str = "Understood, I'll do without it.";
const ENDS_WITHOUT_IT: Move = Move::Turns {
    status: AgentStatus::ReadyForReview,
    activity: "Ready for review",
};

pub struct Played {
    pub events: Vec<BusEvent>,
    pub called: Vec<Called>,
    pub shows: Option<Shows>,
    pub tells: Option<Telling>,
    pub left_at: Option<DateTime<Utc>>,
}

pub struct Called {
    pub agent: Option<String>,
    pub calls: &'static [Call],
}

pub struct Player {
    tellers: Vec<Teller>,
    lead: SessionId,
    cues: std::slice::Iter<'static, Cue>,
    waiting: Option<&'static Role>,
    rests: bool,
    refused: Option<EventId>,
}

impl Player {
    pub(super) fn new(tellers: Vec<Teller>, lead: SessionId, cues: &'static [Cue]) -> Self {
        Self {
            tellers,
            lead,
            cues: cues.iter(),
            waiting: None,
            rests: false,
            refused: None,
        }
    }

    pub(super) fn waiting_for(self, star: &'static Role) -> Self {
        Self {
            waiting: Some(star),
            rests: true,
            ..self
        }
    }

    pub fn begins(&mut self, task: &str) -> Option<(SessionId, Vec<BusEvent>)> {
        let star = self.waiting.take()?;
        let now = time::now();
        let mut teller = Teller::telling(star, now);
        teller.wake(now);
        teller.prompt(task);
        let begun = (teller.session_id(), teller.take_events());
        self.tellers.push(teller);
        self.rests = false;
        Some(begun)
    }

    pub fn goes_on(&mut self) {
        self.rests = self.waiting.is_some();
    }

    pub fn cues_left(&self) -> usize {
        self.cues.len()
    }

    pub fn leads(&self, session: SessionId) -> bool {
        self.lead == session
    }

    pub fn pause(&self) -> Option<Duration> {
        if self.rests {
            return None;
        }
        let next = self.cues.as_slice().first()?;
        Some(Duration::from_millis(u64::from(next.after)))
    }

    pub fn play(&mut self) -> Option<Played> {
        let cue = self.cues.next()?;
        let (lead, refused) = (self.lead, self.refused);
        let teller = self.teller(lead)?;
        let mut called = Vec::new();
        let (mut night, mut left_at) = (Vec::new(), None);
        let (mut shows, mut tells, mut rests) = (None, None, false);
        for step in cue.moves {
            if teller.changes_for(step, refused) {
                continue;
            }
            teller.make(step);
            match step {
                Move::Calls(who, calls) => {
                    let agent = match who {
                        Who::Main => None,
                        Who::Helper(at) => teller.member(*at).map(|(_, agent)| agent),
                    };
                    called.push(Called { agent, calls });
                }
                Move::Shows(place) => shows = Some(*place),
                Move::Tells(telling) => tells = Some(*telling),
                Move::Queues(Night::Falls) => night.extend(minute_night::falls(teller.now)),
                Move::Queues(Night::IsOver) => {
                    let (left, events) = minute_night::is_over(teller.now);
                    left_at = Some(left);
                    night.extend(events);
                }
                Move::Rests => rests = true,
                _ => {}
            }
        }
        let mut events = teller.take_events();
        events.extend(night);
        self.rests = rests;
        Some(Played {
            events,
            called,
            shows,
            tells,
            left_at,
        })
    }

    pub fn prompt(&mut self, session: SessionId, text: &str) -> Vec<BusEvent> {
        let Some(teller) = self.teller(session) else {
            return Vec::new();
        };
        teller.prompt(text);
        teller.works(READING);
        teller.take_events()
    }

    pub fn hear(&mut self, reply: &UserReply) -> Vec<BusEvent> {
        let leads = self.leads(reply.session_id());
        let Some(teller) = self.teller(reply.session_id()) else {
            return Vec::new();
        };
        if let UserReply::PermissionMode { mode, .. } = reply {
            teller.session.permission_mode = *mode;
            return teller.take_events();
        }
        let asked = teller
            .open
            .take_if(|card| request_of(&card.payload) == reply.request_id());
        let Some(mut card) = asked else {
            return Vec::new();
        };
        let refused = answer(&mut card.payload, reply);
        let asker = card.parent_id;
        teller.publish(card, 0);
        if matches!(
            reply,
            UserReply::Permission {
                decision: PermissionDecision::AllowInAuto,
                ..
            }
        ) {
            teller.session.permission_mode = PermissionMode::Auto;
        }
        teller.works(BACK_TO_WORK);
        if refused {
            teller.say(in_the_tongue(REFUSED));
        }
        let ends = refused && leads && asker.is_none();
        if ends {
            teller.make(&ENDS_WITHOUT_IT);
        }
        let events = teller.take_events();
        if ends {
            self.cues = Default::default();
        } else if refused && leads {
            self.refused = asker;
        }
        self.goes_on();
        events
    }

    fn teller(&mut self, session: SessionId) -> Option<&mut Teller> {
        let teller = self
            .tellers
            .iter_mut()
            .find(|teller| teller.session_id() == session)?;
        teller.wake(time::now());
        Some(teller)
    }
}

impl Teller {
    fn changes_for(&self, step: &Move, refused: Option<EventId>) -> bool {
        let (Move::Does(Who::Helper(at), step) | Move::Begins(Who::Helper(at), step)) = step
        else {
            return false;
        };
        matches!(step, Step::Edit { .. } | Step::Shell { .. })
            && refused.is_some_and(|refused| {
                self.member(*at)
                    .is_some_and(|(launch, _)| launch == refused)
            })
    }

    fn works(&mut self, activity: &str) {
        self.session.agent_status = AgentStatus::Working;
        let now = self.now;
        self.session.goes_back_to(line(activity), now);
        self.session.asks_for_nothing();
    }
}

fn request_of(payload: &TracePayload) -> Option<&str> {
    match payload {
        TracePayload::Permission { request_id, .. } | TracePayload::Question { request_id, .. } => {
            Some(request_id)
        }
        _ => None,
    }
}

fn answer(payload: &mut TracePayload, reply: &UserReply) -> bool {
    match (payload, reply) {
        (
            TracePayload::Permission {
                asked, decision, ..
            },
            UserReply::Permission {
                decision: chosen, ..
            },
        ) => {
            *asked = None;
            *decision = Some(*chosen);
            *chosen == PermissionDecision::Deny
        }
        (TracePayload::Question { answer, .. }, UserReply::Question { answer: chosen, .. }) => {
            *answer = Some(*chosen);
            false
        }
        _ => false,
    }
}
