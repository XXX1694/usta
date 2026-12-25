use super::{Proof, latest};

impl Proof {
    pub fn joined(proofs: impl IntoIterator<Item = Proof>) -> Option<Proof> {
        let mut proofs = proofs.into_iter();
        let mut whole = proofs.next()?;
        for next in proofs {
            whole.goes_on_with(next);
        }
        Some(whole)
    }

    fn goes_on_with(&mut self, next: Proof) {
        self.ended_at = self.ended_at.max(next.ended_at);
        self.changed_at = self.changed_at.max(next.changed_at);
        self.helpers += next.helpers;
        self.shared |= next.shared;
        self.said = next.said.or(self.said.take());
        for change in next.changes {
            match self.changes.iter_mut().find(|it| it.path == change.path) {
                Some(known) => *known = change,
                None => self.changes.push(change),
            }
        }
        for check in next.checks {
            self.checks.retain(|known| known.name != check.name);
            self.checks.push(check);
        }
        for check in next.ran {
            latest(&mut self.ran, check);
        }
        for seen in next.seen {
            self.seen.retain(|known| known.what != seen.what);
            self.seen.push(seen);
        }
        let changed_at = self.changed_at;
        let is_before = |at| changed_at.is_some_and(|changed| at < changed);
        let checks = self.checks.iter_mut().chain(&mut self.ran);
        for check in checks {
            check.is_outdated |= is_before(check.started_at);
        }
        for seen in &mut self.seen {
            seen.is_outdated |= is_before(seen.at);
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};

    use crate::ids::SessionId;
    use crate::proof::{Proof, ProvenChange, ProvenCheck};
    use crate::time;

    fn check(name: &str, passed: bool, at: DateTime<Utc>) -> ProvenCheck {
        ProvenCheck {
            name: name.to_owned(),
            command: format!("make {name}"),
            passed,
            ended: None,
            at,
            started_at: at,
            is_outdated: false,
            is_from_earlier: false,
        }
    }

    fn change(path: &str, added: u32) -> ProvenChange {
        ProvenChange {
            path: path.to_owned(),
            added,
            removed: 0,
        }
    }

    #[test]
    fn the_last_word_of_every_check_counts_and_a_later_change_ages_it() {
        let start = time::now();
        let minutes = |minutes| start + TimeDelta::minutes(minutes);
        let session = SessionId::new();
        let mut first = Proof::begins(session, "Fix the rounding", start);
        first.checks = vec![
            check("tests", false, minutes(1)),
            check("lint", true, minutes(2)),
        ];
        first.changes = vec![change("src/total.rs", 3)];
        first.changed_at = Some(minutes(0));
        first.said = Some("Not yet".to_owned());
        let mut second = Proof::begins(session, "continue", minutes(5));
        second.checks = vec![check("tests", true, minutes(8))];
        second.changes = vec![change("src/total.rs", 7), change("src/sum.rs", 1)];
        second.changed_at = Some(minutes(6));
        second.ended_at = minutes(9);

        let whole = Proof::joined([first, second]).unwrap();
        assert_eq!(whole.asked, "Fix the rounding");
        assert_eq!((whole.began_at, whole.ended_at), (start, minutes(9)));
        assert_eq!(whole.said.as_deref(), Some("Not yet"));
        let changes: Vec<_> = whole
            .changes
            .iter()
            .map(|it| (it.path.as_str(), it.added))
            .collect();
        assert_eq!(changes, [("src/total.rs", 7), ("src/sum.rs", 1)]);
        let checks: Vec<_> = whole
            .checks
            .iter()
            .map(|it| (it.name.as_str(), it.passed, it.is_outdated))
            .collect();
        assert_eq!(checks, [("lint", true, true), ("tests", true, false)]);
        assert!(Proof::joined([]).is_none());
    }
}
