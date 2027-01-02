use std::time::{Duration, Instant};

use ade_core::SessionId;
use gpui_kit::SharedString;

use super::branches::{Branch, Branches, Goes, Trunk};
use crate::motion::{Edge, opened};
use crate::tokens::motion::{DONE_STANDS, LEAVES};

struct Left {
    project: Option<SharedString>,
    trunk: usize,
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
    pub(super) fn in_place(&self, mut next: Branches) -> Branches {
        let known = &self.shown.trunks;
        let of = |trunk: &Trunk| known.iter().position(|it| it.project == trunk.project);
        next.trunks
            .sort_by_key(|trunk| of(trunk).unwrap_or(usize::MAX));
        for trunk in &mut next.trunks {
            let known = of(trunk).map_or(&[][..], |at| &known[at].all);
            trunk.all.sort_by_key(|branch| {
                let at = known.iter().position(|it| it.session == branch.session);
                at.unwrap_or(usize::MAX)
            });
        }
        next.at_once(|session| self.shown.has(session))
    }

    pub(super) fn settles(
        &mut self,
        next: &Branches,
        has_landed: impl Fn(SessionId) -> bool,
        (moves, now): (bool, Instant),
    ) {
        if *next != self.shown {
            let was = std::mem::replace(&mut self.shown, next.clone());
            let trunks = was.trunks.into_iter().enumerate();
            for (place, trunk) in trunks.filter(|_| moves) {
                let gone = trunk.all.into_iter().enumerate();
                let gone = gone.filter(|(_, branch)| !next.has(branch.session));
                self.left.extend(gone.map(|(at, branch)| Left {
                    project: trunk.project.clone(),
                    trunk: place,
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
                None => {
                    let trunk = Trunk {
                        project: left.project.clone(),
                        base: left.base.clone(),
                        all: vec![branch],
                    };
                    let at = left.trunk.min(branches.trunks.len());
                    branches.trunks.insert(at, trunk);
                }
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
    use crate::tokens::home::BRANCHES_AT_ONCE;

    fn branches(sessions: &[SessionId]) -> Branches {
        let branch = |session: &SessionId| Branch {
            session: *session,
            rank: 0,
            name: "feature/face-id".into(),
            base: Some("main".into()),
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
            ..Branches::default()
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
    fn a_branch_keeps_its_place_while_one_looks_and_a_new_one_comes_under_it() {
        let [one, two, new] = [SessionId::new(), SessionId::new(), SessionId::new()];
        let trunk = |project: &'static str, sessions: &[SessionId]| Trunk {
            project: Some(project.into()),
            ..branches(sessions).trunks.remove(0)
        };
        let of = |trunks: Vec<Trunk>| Branches {
            trunks,
            ..Branches::default()
        };
        let first = of(vec![trunk("harbor", &[one, two]), trunk("atlas", &[new])]);
        let start = Instant::now();
        let mut leaving = Leaving::default();
        assert_eq!(leaving.in_place(first.clone()), first, "the first look");
        leaving.settles(&first, |_| false, (true, start));
        let answered = of(vec![trunk("atlas", &[new]), trunk("harbor", &[two, one])]);
        assert_eq!(leaving.in_place(answered), first);
        let came = SessionId::new();
        let more = of(vec![trunk("ledger", &[came]), trunk("atlas", &[came, new])]);
        let more = leaving.in_place(more);
        assert_eq!(order(&more), [new, came, came]);

        let rest = leaving.in_place(of(vec![trunk("atlas", &[new])]));
        leaving.settles(&rest, |_| false, (true, start));
        let shown = leaving.among(rest, start);
        assert_eq!(
            order(&shown),
            [one, two, new],
            "who leaves folds where it stood"
        );
    }

    #[test]
    fn of_many_branches_the_shown_ones_stay_when_another_one_comes_first() {
        let sessions: Vec<SessionId> = (0..BRANCHES_AT_ONCE + 2)
            .map(|_| SessionId::new())
            .collect();
        let ranked = |order: &[SessionId]| {
            let mut all = branches(order);
            for (rank, branch) in all.trunks[0].all.iter_mut().enumerate() {
                branch.rank = rank;
            }
            all
        };
        let mut leaving = Leaving::default();
        let first = leaving.in_place(ranked(&sessions));
        assert_eq!(order(&first), sessions[..BRANCHES_AT_ONCE]);
        assert_eq!(first.more, 2);
        leaving.settles(&first, |_| false, (true, Instant::now()));
        let mut turned = sessions.clone();
        turned.rotate_right(1);
        let mut turned = ranked(&turned);
        turned.trunks[0].all[0].section = HomeKey::NeedsYou;
        turned.trunks[0].all[0].base = Some("release".into());
        let then = leaving.in_place(turned);
        assert!(then.more_wait, "who waits is told beside the count");
        assert_eq!(then.trunks[0].base.as_deref(), Some("main"));
        assert_eq!(order(&then), sessions[..BRANCHES_AT_ONCE]);
        assert_eq!(then.more, 2);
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
