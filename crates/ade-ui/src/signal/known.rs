use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};
use ade_words::{Tongue, tongue};
use chrono::{DateTime, Utc};

use super::Line;

#[derive(Debug)]
struct Known {
    session: Arc<TaskSession>,
    line: Rc<Line>,
}

#[derive(Debug, Default)]
struct Page {
    said: Option<(Tongue, i64)>,
    lines: HashMap<SessionId, Known>,
}

#[derive(Debug, Default)]
pub(crate) struct Lines(RefCell<Page>);

impl Lines {
    pub(super) fn of(
        &self,
        session: &Arc<TaskSession>,
        now: DateTime<Utc>,
        tell: impl FnOnce() -> Line,
    ) -> Rc<Line> {
        let said = Some((tongue(), now.timestamp()));
        if self.0.borrow().said != said {
            *self.0.borrow_mut() = Page {
                said,
                lines: HashMap::new(),
            };
        }
        if let Some(known) = self.0.borrow().lines.get(&session.id)
            && Arc::ptr_eq(&known.session, session)
        {
            return Rc::clone(&known.line);
        }
        let line = Rc::new(tell());
        let known = Known {
            session: Arc::clone(session),
            line: Rc::clone(&line),
        };
        self.0.borrow_mut().lines.insert(session.id, known);
        line
    }

    pub(crate) fn forget(&self) {
        self.0.borrow_mut().lines.clear();
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{AgentStatus, time};
    use ade_words::here;
    use chrono::TimeDelta;

    use super::*;
    use crate::signal::{Around, line};

    fn working() -> Arc<TaskSession> {
        let session = TaskSession::new("Uneven splits", "Begin", "/work/harbor_app");
        Arc::new(session.with_agent_status(AgentStatus::Working))
    }

    fn told(lines: &Lines, session: &Arc<TaskSession>, now: DateTime<Utc>) -> Rc<Line> {
        lines.of(session, now, || line(session, &Around::default(), now))
    }

    #[test]
    fn a_line_is_worded_once_until_something_it_tells_has_changed() {
        let _english = here(Tongue::English);
        let start = DateTime::from_timestamp(time::now().timestamp(), 0).unwrap();
        let (lines, session) = (Lines::default(), working());
        let first = told(&lines, &session, start);
        let within = start + TimeDelta::milliseconds(999);
        assert!(Rc::ptr_eq(&first, &told(&lines, &session, within)));

        let touched = Arc::new((*session).clone());
        let anew = told(&lines, &touched, start);
        assert!(!Rc::ptr_eq(&first, &anew), "the session was told again");

        let later = start + TimeDelta::seconds(1);
        let next = told(&lines, &touched, later);
        assert!(
            !Rc::ptr_eq(&anew, &next),
            "a line does not outlive a second"
        );

        lines.forget();
        let after = told(&lines, &touched, later);
        assert!(!Rc::ptr_eq(&next, &after), "something else has changed");

        let _russian = here(Tongue::Russian);
        let turned = told(&lines, &touched, later);
        assert_ne!(after.text, turned.text, "another tongue says it anew");
    }
}
