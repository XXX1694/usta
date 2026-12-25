use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_words::{Tongue, tongue};
use chrono::{DateTime, TimeDelta, Utc};

use super::{Around, Line, line};

const STANDS: TimeDelta = TimeDelta::seconds(1);

#[derive(Debug)]
struct Known {
    session: Arc<TaskSession>,
    around: Around,
    tongue: Tongue,
    at: DateTime<Utc>,
    line: Rc<Line>,
}

impl Known {
    fn stands(&self, session: &Arc<TaskSession>, around: &Around, now: DateTime<Utc>) -> bool {
        let age = now - self.at;
        Arc::ptr_eq(&self.session, session)
            && self.tongue == tongue()
            && (TimeDelta::zero()..STANDS).contains(&age)
            && self.around == *around
    }
}

#[derive(Debug, Default)]
pub(super) struct Lines(RefCell<HashMap<SessionId, Known>>);

impl Lines {
    pub(super) fn of(
        &self,
        session: &Arc<TaskSession>,
        around: Around,
        now: DateTime<Utc>,
    ) -> Rc<Line> {
        let mut all = self.0.borrow_mut();
        if let Some(known) = all.get(&session.id)
            && known.stands(session, &around, now)
        {
            return Rc::clone(&known.line);
        }
        let told = Rc::new(line(session, &around, now));
        let known = Known {
            session: Arc::clone(session),
            around,
            tongue: tongue(),
            at: now,
            line: Rc::clone(&told),
        };
        all.insert(session.id, known);
        told
    }

    pub(super) fn forget(&self, session: SessionId) {
        self.0.borrow_mut().remove(&session);
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{AgentStatus, time};
    use ade_words::here;

    use super::*;

    fn working() -> Arc<TaskSession> {
        let session = TaskSession::new("Uneven splits", "Begin", "/work/harbor_app");
        Arc::new(session.with_agent_status(AgentStatus::Working))
    }

    #[test]
    fn a_line_is_made_again_only_when_something_it_tells_has_changed() {
        let _english = here(Tongue::English);
        let (lines, session, now) = (Lines::default(), working(), time::now());
        let first = lines.of(&session, Around::default(), now);
        let again = lines.of(&session, Around::default(), now);
        assert!(Rc::ptr_eq(&first, &again));

        let waits = Around {
            queued: 1,
            ..Around::default()
        };
        assert!(!Rc::ptr_eq(&first, &lines.of(&session, waits, now)));
        let touched = Arc::new((*session).clone());
        let first = lines.of(&session, Around::default(), now);
        assert!(!Rc::ptr_eq(
            &first,
            &lines.of(&touched, Around::default(), now)
        ));

        let first = lines.of(&session, Around::default(), now);
        let _russian = here(Tongue::Russian);
        let turned = lines.of(&session, Around::default(), now);
        assert_ne!(first.text, turned.text, "another tongue says it anew");
    }

    #[test]
    fn a_line_does_not_outlive_a_second() {
        let (lines, session, now) = (Lines::default(), working(), time::now());
        let first = lines.of(&session, Around::default(), now);
        let soon = now + TimeDelta::milliseconds(999);
        assert!(Rc::ptr_eq(
            &first,
            &lines.of(&session, Around::default(), soon)
        ));
        for other in [now + STANDS, now - TimeDelta::milliseconds(1)] {
            let first = lines.of(&session, Around::default(), now);
            let then = lines.of(&session, Around::default(), other);
            assert!(!Rc::ptr_eq(&first, &then));
        }
    }
}
