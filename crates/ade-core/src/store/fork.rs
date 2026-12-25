use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};

use super::codec::millis;
use super::details::row;
use super::{Store, session};
use crate::error::StoreError;
use crate::ids::{EventId, SessionId};
use crate::session::TaskSession;
use crate::trace::{TraceEvent, TracePayload};

fn moved(event: TraceEvent, to: SessionId) -> TraceEvent {
    let anew = |id: EventId| EventId::derived(to, &id.to_string());
    let mut event = event.settled();
    event.id = anew(event.id);
    event.session_id = to;
    event.parent_id = event.parent_id.map(anew);
    match &mut event.payload {
        TracePayload::Letter { member, .. } => *member = member.map(anew),
        TracePayload::Report { under, .. } => *under = under.map(anew),
        TracePayload::Redrawn { drawing } => *drawing = anew(*drawing),
        _ => {}
    }
    event
}

fn counts_from_here(
    connection: &Connection,
    from: SessionId,
    to: SessionId,
) -> Result<(), StoreError> {
    connection.execute(
        "INSERT OR IGNORE INTO spending_totals (session_id, total) \
         SELECT ?2, total FROM spending_totals WHERE session_id = ?1 AND total > 0",
        params![from.to_string(), to.to_string()],
    )?;
    Ok(())
}

impl Store {
    pub fn fork_session(
        &self,
        from: SessionId,
        until: Option<DateTime<Utc>>,
        fork: &TaskSession,
    ) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        session::upsert(&transaction, fork)?;
        counts_from_here(&transaction, from, fork.id)?;
        let until = until.map_or(i64::MAX, millis);
        let told = row::events(
            &transaction,
            "WHERE session_id = ?1 AND started_at < ?2 ORDER BY started_at, id",
            params![from.to_string(), until],
        )?;
        for event in told {
            row::upsert(&transaction, &moved(event, fork.id))?;
        }
        Ok(transaction.commit()?)
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;
    use crate::session::Stage;
    use crate::spent::Spent;
    use crate::time;
    use crate::trace::{PermissionDecision, TraceKind};

    struct Talk {
        store: Store,
        original: TaskSession,
        said: Vec<TraceEvent>,
    }

    fn talk() -> Talk {
        let store = Store::open_in_memory().unwrap();
        let mut original = TaskSession::new("Trip totals", "Add them up", "/work/harbor");
        original.spent = Some(Spent {
            dollars: 0.5,
            ..Spent::default()
        });
        store.upsert_session(&original).unwrap();
        let begun = time::now();
        let at = |minutes: i64| begun + TimeDelta::minutes(minutes);
        let told = |kind: TraceKind, words: &str, minutes: i64| {
            TraceEvent::new(original.id, Stage::Direct, "claude", kind, words)
                .with_timestamps(at(minutes), Some(at(minutes)))
        };
        let helper = told(TraceKind::Subagent, "Reads the totals", 1);
        let step = told(TraceKind::Command, "grep total", 2).with_parent(helper.id);
        let said = vec![
            told(TraceKind::Prompt, "Add them up", 0),
            helper,
            step,
            told(TraceKind::Message, "Added", 3),
            told(TraceKind::Prompt, "Now in euros", 4),
            told(TraceKind::Message, "In euros", 5),
        ];
        for event in &said {
            store.upsert_trace_event(event).unwrap();
        }
        Talk {
            store,
            original,
            said,
        }
    }

    #[test]
    fn a_fork_has_the_talk_up_to_the_message_and_the_original_has_all_of_it() {
        let Talk {
            store,
            original,
            said,
        } = talk();
        let fork = TaskSession::new("Trip totals, apart", "Add them up", "/work/harbor");
        let until = Some(said[4].started_at);
        store.fork_session(original.id, until, &fork).unwrap();

        let kept = store.trace_events(fork.id).unwrap();
        let words: Vec<&str> = kept.iter().map(|event| event.summary.as_str()).collect();
        assert_eq!(
            words,
            ["Add them up", "Reads the totals", "grep total", "Added"]
        );
        assert_eq!(
            kept[2].parent_id,
            Some(kept[1].id),
            "a step stays with its helper"
        );
        assert!(kept.iter().all(|event| event.session_id == fork.id));
        assert_eq!(store.trace_events(original.id).unwrap(), said);

        let mine = TraceEvent::new(fork.id, Stage::Direct, "claude", TraceKind::Prompt, "Mine");
        store.upsert_trace_event(&mine).unwrap();
        assert_eq!(store.trace_events(original.id).unwrap().len(), said.len());
        assert_eq!(store.trace_events(fork.id).unwrap().len(), kept.len() + 1);
    }

    #[test]
    fn a_whole_talk_goes_along_and_nothing_in_it_asks_any_more() {
        let Talk {
            store, original, ..
        } = talk();
        let asks = TraceEvent::new(
            original.id,
            Stage::Direct,
            "claude",
            TraceKind::Permission,
            "Bash",
        )
        .with_payload(TracePayload::Permission {
            request_id: "r1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "npm install".to_owned(),
            asked: None,
            decision: None,
            settled: None,
        });
        store.upsert_trace_event(&asks).unwrap();
        let fork = TaskSession::new("Trip totals, apart", "", "/work/harbor");
        store.fork_session(original.id, None, &fork).unwrap();
        let kept = store.trace_events(fork.id).unwrap();
        assert_eq!(kept.len(), 7);
        let decision = kept.iter().find_map(|event| match &event.payload {
            TracePayload::Permission { decision, .. } => *decision,
            _ => None,
        });
        assert_eq!(decision, Some(PermissionDecision::Cancelled));
        let waits = store.trace_events(original.id).unwrap();
        assert!(waits.iter().any(TraceEvent::awaits_user));
    }

    #[test]
    fn what_the_original_has_spent_is_not_spent_again() {
        let Talk {
            store, original, ..
        } = talk();
        let mut fork = TaskSession::new("Trip totals, apart", "", "/work/harbor");
        store.fork_session(original.id, None, &fork).unwrap();
        let mut spends = |dollars: f64| {
            fork.spent = Some(Spent {
                dollars,
                ..Spent::default()
            });
            store.upsert_session(&fork).unwrap();
            let all = store.spending_of(1).unwrap();
            all.iter().map(|it| it.dollars).sum::<f64>()
        };
        assert_eq!(spends(0.5), 0.5, "the talk that came along");
        assert_eq!(spends(0.75), 0.75);
    }
}
