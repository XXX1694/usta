use std::collections::HashSet;

use ade_core::{Checkpoint, Moment};

use super::points::moment;
use super::shadow::Shadow;
use crate::error::GitError;

pub(super) struct Hands {
    pub(super) mine: HashSet<String>,
    pub(super) agents: HashSet<String>,
    pub(super) is_known: bool,
}

impl Shadow {
    pub(super) fn hands_since(
        &self,
        session: &str,
        id: &str,
        now: &str,
    ) -> Result<Hands, GitError> {
        let mut hands = Hands {
            mine: HashSet::new(),
            agents: HashSet::new(),
            is_known: true,
        };
        let number = |point: &Checkpoint| point.id.parse::<u64>().unwrap_or_default();
        let wanted: u64 = id.parse().unwrap_or_default();
        let since = self.kept(session)?.into_iter();
        let mut before: Option<(Moment, String)> = None;
        for point in since.filter(|point| number(point) >= wanted) {
            let commit = self.commit(session, &point.id)?;
            hands.takes(self, before.as_ref(), Some(point.moment), &commit)?;
            before = Some((point.moment, commit));
        }
        hands.takes(self, before.as_ref(), None, now)?;
        hands.mine.extend(self.saved_by_hand_since(moment(id)));
        Ok(hands)
    }
}

impl Hands {
    fn takes(
        &mut self,
        shadow: &Shadow,
        before: Option<&(Moment, String)>,
        then: Option<Moment>,
        commit: &str,
    ) -> Result<(), GitError> {
        let Some((moment, from)) = before else {
            return Ok(());
        };
        let changed = || -> Result<Vec<String>, GitError> {
            let changes = shadow.differences(from, commit)?.into_iter();
            Ok(changes.map(|change| change.path).collect())
        };
        match (moment, then) {
            (Moment::After, _) => self.mine.extend(changed()?),
            (Moment::Before | Moment::Again, Some(Moment::After)) => {
                self.agents.extend(changed()?);
            }
            (Moment::Before | Moment::Again, _) => {
                let changed = changed()?;
                self.is_known &= changed.is_empty();
                self.agents.extend(changed);
            }
            (Moment::Saved, _) => {}
        }
        Ok(())
    }
}
