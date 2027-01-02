use std::time::{Duration, Instant};

use ade_core::SessionId;
use gpui_kit::SharedString;

use super::branches::{Branch, Branches, Goes, Trunk};
use crate::motion::{Edge, opened};
use crate::tokens::motion::{DONE_STANDS, LEAVES};

struct Left {
    project: Option<SharedString>,
    base: Option<SharedString>,
    at: usize,
    branch: Branch,
    has_landed: bool,
    since: Instant,
}

#[derive(Default)]
pub(super) struct Leaving {
    shown: Branches,
    left: Vec<Left>,
}

impl Left {
    fn stands(&self) -> Duration {
        match self.has_landed {
            true => DONE_STANDS,
            false => Duration::ZERO,
        }
    }

    fn goes(&self, now: Instant) -> Option<Goes> {
        let passed = now.saturating_duration_since(self.since);
        let folds = passed.checked_sub(self.stands());
        let edge = folds.map_or(Edge::WHOLE, Edge::leaving);
        folds.is_none_or(|folds| folds < LEAVES).then(|| Goes {
            edge,
            has_landed: self.has_landed,
            flowed: if self.has_landed { opened(passed) } else { 0. },
        })
    }
}

impl Leaving {
    pub(super) fn settles(
        &mut self,
        next: &Branches,
        has_landed: impl Fn(SessionId) -> bool,
        (moves, now): (bool, Instant),
    ) {
        if *next != self.shown {
            let was = std::mem::replace(&mut self.shown, next.clone());
            for trunk in was.trunks.into_iter().filter(|_| moves) {
                let gone = trunk.all.into_iter().enumerate();
                let gone = gone.filter(|(_, branch)| !next.has(branch.session));
                self.left.extend(gone.map(|(at, branch)| Left {
                    project: trunk.project.clone(),
                    base: trunk.base.clone(),
                    at,
                    has_landed: has_landed(branch.session),
                    branch,
                    since: now,
                }));
            }
        }
        self.left
            .retain(|left| moves && !next.has(left.branch.session) && left.goes(now).is_some());
    }

    pub(super) fn moves(&self) -> bool {
        !self.left.is_empty()
    }

    pub(super) fn among(&self, mut branches: Branches, now: Instant) -> Branches {
        for left in &self.left {
            let goes = left.goes(now);
            let branch = Branch {
                goes,
                ..left.branch.clone()
            };
            let of_it = |trunk: &&mut Trunk| trunk.project == left.project;
            match branches.trunks.iter_mut().find(of_it) {
                Some(trunk) => {
                    let at = left.at.min(trunk.all.len());
                    trunk.all.insert(at, branch);
                }
                None => branches.trunks.push(Trunk {
                    project: left.project.clone(),
                    base: left.base.clone(),
                    all: vec![branch],
                }),
            }
        }
        branches
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cockpit::HomeKey;
    use crate::signal::Sign;

    fn branches(sessions: &[SessionId]) -> Branches {
        let branch = |session: &SessionId| Branch {
            session: *session,
            name: "feature/face-id".into(),
            changed: None,
            section: HomeKey::Review,
            sign: Sign::Ready,
            goes: None,
        };
        let trunk = Trunk {
            project: Some("harbor".into()),
            base: Some("main".into()),
            all: sessions.iter().map(branch).collect(),
        };
        Branches {
            trunks: vec![trunk; usize::from(!sessions.is_empty())],
            more: 0,
        }
    }

    fn order(shown: &Branches) -> Vec<SessionId> {
        let all = shown.trunks.iter().flat_map(|trunk| &trunk.all);
        all.map(|branch| branch.session).collect()
    }

    #[test]
    fn a_merged_branch_says_so_flows_into_its_base_and_folds() {
        let [one, two] = [SessionId::new(), SessionId::new()];
        let (both, rest) = (branches(&[one, two]), branches(&[two]));
        let start = Instant::now();
        let mut leaving = Leaving::default();
        leaving.settles(&both, |_| true, (true, start));
        assert!(!leaving.moves(), "the first look moves nothing");
        leaving.settles(&rest, |_| true, (true, start));
        let shown = leaving.among(rest.clone(), start);
        assert_eq!(order(&shown), [one, two], "it stands on its place");
        let goes = |leaving: &Leaving, millis: u64| {
            let at = start + Duration::from_millis(millis);
            leaving.among(rest.clone(), at).trunks[0].all[0].goes
        };
        let begins = goes(&leaving, 0).unwrap();
        assert!(begins.has_landed && begins.edge == Edge::WHOLE);
        let stands = goes(&leaving, 500).unwrap();
        assert_eq!((stands.edge, stands.flowed), (Edge::WHOLE, 1.));
        assert!(goes(&leaving, 700).unwrap().edge.opened < 1.);
        leaving.settles(
            &rest,
            |_| true,
            (
                true,
                start + DONE_STANDS + LEAVES + Duration::from_millis(1),
            ),
        );
        assert!(!leaving.moves());
        assert_eq!(order(&leaving.among(rest.clone(), start)), [two]);
    }

    #[test]
    fn the_last_branch_takes_its_trunk_along_and_without_motion_nothing_stays() {
        let one = SessionId::new();
        let (all, none) = (branches(&[one]), Branches::default());
        let start = Instant::now();
        let mut leaving = Leaving::default();
        leaving.settles(&all, |_| false, (true, start));
        leaving.settles(&none, |_| false, (true, start));
        let shown = leaving.among(none.clone(), start + Duration::from_millis(100));
        let edge = shown.trunks[0].leaves().expect("the whole trunk goes");
        assert!(edge.opened < 1. && edge.opened > 0.);

        leaving.settles(&all, |_| false, (true, start));
        assert!(!leaving.moves(), "whoever comes back does not leave");
        leaving.settles(&none, |_| false, (false, start));
        assert!(!leaving.moves());
    }
}
