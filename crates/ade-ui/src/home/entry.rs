use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentStatus, TaskSession, VariantGroupId, time};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::{App, Entity};

use super::away::Away;
use super::queue;
use crate::cockpit::{Cockpit, HomeKey};
use crate::signal::{self, Line, Sign};
use crate::workline::Drawn;

#[derive(Clone)]
pub(super) struct Entry {
    pub(super) session: Arc<TaskSession>,
    pub(super) section: HomeKey,
    pub(super) line: Rc<Line>,
    pub(super) has_its_change: bool,
    pub(super) asked: Option<String>,
    pub(super) compares: Option<VariantGroupId>,
    pub(super) asks_at_rest: bool,
    pub(super) work: Option<Drawn>,
    way_to_the_pr: Option<&'static str>,
}

impl Entry {
    fn of(
        session: &Arc<TaskSession>,
        is_alone: bool,
        cockpit: &Cockpit,
        now: DateTime<Utc>,
    ) -> Self {
        let line = signal::known(session, cockpit, now);
        let section = HomeKey::told_by(line.sign, session);
        let has_edited = match cockpit.has_handed_all_in(session) {
            true => Some(false),
            false => cockpit
                .has_edited(session)
                .or_else(|| cockpit.has_loose_work(session)),
        };
        let is_its_own = match has_edited {
            Some(true) => true,
            Some(false) => session.slot.is_some() || (is_alone && section != HomeKey::Idle),
            None => session.slot.is_some() || is_alone,
        };
        let group = cockpit.state().ways().open_one(session.id);
        let (works, was_begun) = (section == HomeKey::Working, line.sign != Sign::NotStarted);
        let tells_its_request = works && group.is_none();
        Self {
            session: Arc::clone(session),
            section,
            line,
            has_its_change: session.diff.files > 0 && was_begun && is_its_own,
            asked: tells_its_request
                .then(|| cockpit.last_request(session))
                .flatten(),
            compares: group.filter(|it| it.is_judged).map(|it| it.id),
            asks_at_rest: cockpit.asks_at_rest(session.id),
            work: cockpit
                .line_of(session.id)
                .filter(|_| works)
                .and_then(|line| Drawn::on_home(session, line, cockpit)),
            way_to_the_pr: cockpit.way_to_the_pr(session.id),
        }
    }

    pub(super) fn fell_meanwhile(&self) -> bool {
        self.section == HomeKey::Away && self.line.sign == Sign::Failed
    }

    pub(super) fn waits_to_be_sent(&self) -> bool {
        let is_said = self.line.proof.as_deref() == Some(say::home::not_sent());
        self.line.sign == Sign::Ready && is_said
    }

    pub(super) fn can_be_reviewed(&self) -> bool {
        self.line.sign == Sign::Ready && self.has_its_change
    }

    pub(super) fn waits_for_an_answer(&self) -> bool {
        self.session.agent_status == AgentStatus::NeedsYou && self.session.trouble.is_none()
    }

    pub(super) fn way(&self) -> &'static str {
        match self.waits_for_an_answer() || self.asks_at_rest {
            true => say::home::answer(),
            false => self.way_to_the_pr.unwrap_or(say::home::open()),
        }
    }
}

pub(super) fn entries(cockpit: &Entity<Cockpit>, away: &Away, cx: &App) -> Vec<Entry> {
    let (cockpit, now) = (cockpit.read(cx), time::now());
    let shown = cockpit.state().on_home();
    let mut folders: HashMap<&Path, usize> = HashMap::new();
    for session in &shown {
        *folders.entry(&session.project_root).or_default() += 1;
    }
    let is_alone = |session: &TaskSession| folders.get(&*session.project_root) == Some(&1);
    let mut entries: Vec<Entry> = shown
        .iter()
        .filter(|session| !queue::tells_of(session.id, cockpit))
        .map(|session| away.places(Entry::of(session, is_alone(session), cockpit, now)))
        .collect();
    entries.sort_by_key(|entry| {
        let section = HomeKey::ORDER.iter().position(|key| *key == entry.section);
        let is_fine = entry.section == HomeKey::Away && entry.line.sign != Sign::Failed;
        (section, is_fine)
    });
    entries
}
