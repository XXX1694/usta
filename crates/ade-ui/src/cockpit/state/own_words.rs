use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{
    EventId, QueueSend, QueuedTask, SendWhy, SessionId, TimelineItem, TraceEvent, TraceKind,
};
use chrono::{DateTime, TimeDelta, Utc};

use super::{Change, CockpitState};
use crate::session::body_of;
use crate::trouble::GO_ON;

const SAID_BY: &str = "usta";
const HEARD_WITHIN: TimeDelta = TimeDelta::seconds(20);
const A_MOMENT: TimeDelta = TimeDelta::milliseconds(1);

pub(crate) fn is_said_by_usta(event: &TraceEvent) -> bool {
    event.agent == SAID_BY
}

pub(in crate::cockpit) fn asks_to_go_on(event: &TraceEvent) -> bool {
    event.kind == TraceKind::Prompt && body_of(event).trim() == GO_ON
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::cockpit) struct Typed {
    session: SessionId,
    from: DateTime<Utc>,
    until: DateTime<Utc>,
}

impl Typed {
    pub(in crate::cockpit) fn at_the_host(sends: &[QueueSend], tasks: &[QueuedTask]) -> Vec<Self> {
        let goes_on = |send: &&QueueSend| matches!(send.why, SendWhy::Mend | SendWhy::Reset);
        let sends = sends.iter().filter(goes_on);
        let typed = sends.filter_map(|send| {
            let task = tasks.iter().find(|task| Some(task.id) == send.task_id)?;
            let from = send.typed_at?;
            let heard = send.heard_at.filter(|heard| *heard > from);
            Some(Self {
                session: task.session_id?,
                from,
                until: heard.unwrap_or(from + HEARD_WITHIN) + A_MOMENT,
            })
        });
        typed.collect()
    }

    fn is_heard_in(&self, event: &TraceEvent) -> bool {
        let at = event.started_at;
        self.session == event.session_id && self.from <= at && at <= self.until
    }
}

#[derive(Clone, Debug, Default)]
pub(in crate::cockpit) struct OwnWords {
    pressed: HashMap<SessionId, DateTime<Utc>>,
    pub(in crate::cockpit) by_a_press: Vec<EventId>,
    pub(in crate::cockpit) typed: Vec<Typed>,
}

impl OwnWords {
    pub(in crate::cockpit) fn was_pressed(&mut self, session: SessionId, at: DateTime<Utc>) {
        self.pressed.insert(session, at);
    }

    pub(in crate::cockpit) fn went_nowhere(&mut self, session: SessionId) {
        self.pressed.remove(&session);
    }

    pub(in crate::cockpit) fn answers_a_press(&mut self, event: &TraceEvent) -> bool {
        let is_own = event.kind == TraceKind::Prompt && event.parent_id.is_none();
        let session = event.session_id;
        let pressed = self.pressed.get(&session);
        if !is_own || pressed.is_none_or(|pressed| event.started_at < *pressed) {
            return false;
        }
        self.pressed.remove(&session);
        asks_to_go_on(event)
    }

    fn has(&self, event: &TraceEvent) -> bool {
        asks_to_go_on(event)
            && (self.by_a_press.contains(&event.id)
                || self.typed.iter().any(|typed| typed.is_heard_in(event)))
    }

    pub(in crate::cockpit) fn signs(&self, mut event: TraceEvent) -> TraceEvent {
        if self.has(&event) {
            SAID_BY.clone_into(&mut event.agent);
        }
        event
    }
}

impl CockpitState {
    pub(in crate::cockpit) fn signs_what_is_told(&mut self) -> Vec<Change> {
        let mut changes = Vec::new();
        for (session, timeline) in &mut self.timelines {
            let unsigned = timeline.items().iter().filter_map(|item| match item {
                TimelineItem::Prompt(event) if !is_said_by_usta(event) => Some(event),
                _ => None,
            });
            let own = unsigned.filter(|event| self.own_words.has(event));
            let own: Vec<TraceEvent> = own.map(|event| TraceEvent::clone(event)).collect();
            for event in own {
                let change = timeline.apply(Arc::new(self.own_words.signs(event)));
                changes.extend(change.map(|change| Change::Timeline {
                    session: *session,
                    change,
                    trimmed_before: timeline.trimmed(),
                }));
            }
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{ProjectId, QueueDraft, Stage, TracePayload, time};

    use super::*;

    fn says(session: SessionId, text: &str, at: DateTime<Utc>) -> TraceEvent {
        let payload = TracePayload::Text {
            text: text.to_owned(),
        };
        TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Prompt, text)
            .with_payload(payload)
            .with_timestamps(at, Some(at))
    }

    fn after(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000, 0).unwrap() + TimeDelta::seconds(seconds)
    }

    #[test]
    fn only_the_first_word_after_a_press_is_of_the_button() {
        let (session, other) = (SessionId::new(), SessionId::new());
        let mut own = OwnWords::default();
        assert!(!own.answers_a_press(&says(session, GO_ON, after(0))));
        own.was_pressed(session, after(1));
        assert!(!own.answers_a_press(&says(session, GO_ON, after(0))));
        assert!(!own.answers_a_press(&says(other, GO_ON, after(2))));
        assert!(own.answers_a_press(&says(session, GO_ON, after(2))));
        assert!(!own.answers_a_press(&says(session, GO_ON, after(3))));

        own.was_pressed(session, after(4));
        assert!(!own.answers_a_press(&says(session, "Name the tea", after(5))));
        assert!(!own.answers_a_press(&says(session, GO_ON, after(6))));
    }

    #[test]
    fn what_the_host_typed_at_night_is_known_from_its_own_record() {
        let draft = QueueDraft::new(ProjectId::new(), "Name the tea");
        let mut task = QueuedTask::new(draft, 0, after(0));
        let session = SessionId::new();
        task.session_id = Some(session);
        let send = |why, typed: i64, heard: Option<i64>| {
            let mut send = task.send(why, 1, after(typed)).unwrap();
            (send.typed_at, send.heard_at) = (Some(after(typed)), heard.map(after));
            send
        };
        let sends = [
            send(SendWhy::Task, 10, Some(11)),
            send(SendWhy::Mend, 100, Some(102)),
            send(SendWhy::Reset, 200, None),
        ];
        let own = OwnWords {
            typed: Typed::at_the_host(&sends, std::slice::from_ref(&task)),
            ..OwnWords::default()
        };
        let is_signed = |event| is_said_by_usta(&own.signs(event));
        for (at, theirs) in [
            (11, false),
            (99, false),
            (102, true),
            (104, false),
            (201, true),
            (230, false),
        ] {
            assert_eq!(is_signed(says(session, GO_ON, after(at))), theirs, "{at}");
        }
        assert!(!is_signed(says(session, "Go on", after(102))));
        assert!(!is_signed(says(SessionId::new(), GO_ON, after(102))));
        assert!(!is_said_by_usta(&says(session, GO_ON, time::now())));
    }
}
