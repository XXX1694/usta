use super::ran::Known;
use super::{Ended, Proof, ProvenCheck, counted};

const TESTS: [&str; 2] = ["test", "tests"];

pub fn names_all_the_tests(check: &str) -> bool {
    TESTS.contains(&check)
}

#[derive(Debug, Default)]
pub(super) struct Standing<'a> {
    pub(super) holds: Vec<&'a ProvenCheck>,
    pub(super) parts: Vec<&'a ProvenCheck>,
    pub(super) stale: Vec<&'a ProvenCheck>,
    pub(super) troubled: Vec<&'a ProvenCheck>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Again {
    Whole,
    Any,
}

impl ProvenCheck {
    pub(super) fn reaches(&mut self, known: &Known) {
        self.suites.clone_from(&known.suites);
        self.is_part = known.is_part;
    }

    pub(super) fn counts(&mut self, output: &str, runs_tests: bool) {
        if self.passed && runs_tests && counted::no_test_ran(output) {
            self.passed = false;
            self.ended = Some(Ended::NoTests);
        }
    }

    pub(super) fn is_all_the_tests(&self) -> bool {
        names_all_the_tests(&self.name)
    }

    fn runs_tests(&self) -> bool {
        let runner = |suite: &String| {
            let runner = suite.split(" @ ").next().unwrap_or_default();
            super::reach::runs_tests(runner)
        };
        !self.suites.is_empty() && self.suites.iter().all(runner)
    }

    fn is_answered_by(&self, holding: &[&ProvenCheck], again: Again) -> bool {
        let later = |run: &&&ProvenCheck| {
            let is_later = self.passed || run.started_at >= self.started_at;
            is_later && !std::ptr::eq::<ProvenCheck>(**run, self)
        };
        let by_a_suite = |suite: &String| {
            let mut runs = holding.iter().filter(later);
            runs.any(|run| run.suites.contains(suite) && (again == Again::Any || !run.is_part))
        };
        let by_the_project = || {
            let mut runs = holding.iter().filter(later);
            self.runs_tests() && runs.any(|run| run.is_all_the_tests())
        };
        let by_suites = !self.suites.is_empty() && self.suites.iter().all(by_a_suite);
        by_suites || !self.is_of_the_project() && by_the_project()
    }
}

impl Proof {
    pub fn was_checked_by_the_agent_alone(&self) -> bool {
        let has_one = |checks: &[ProvenCheck]| checks.iter().any(ProvenCheck::holds);
        has_one(&self.ran) && !has_one(&self.checks)
    }

    pub fn checks_of_the_project_hold(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(ProvenCheck::holds)
    }

    pub(super) fn standing(&self) -> Standing<'_> {
        let all = || self.checks.iter().chain(&self.ran);
        let holding: Vec<&ProvenCheck> = all().filter(|check| check.holds()).collect();
        let mut standing = Standing::default();
        for check in all() {
            if check.is_answered_by(&holding, Again::Whole)
                && (!check.holds() || check.is_only_a_part())
            {
                continue;
            }
            let is_run_again = check.is_answered_by(&holding, Again::Any);
            if check.holds() {
                standing.holds.push(check);
                if check.is_only_a_part() {
                    standing.parts.push(check);
                }
            } else if check.passed || check.is_outdated && is_run_again {
                standing.stale.push(check);
            } else if !(is_run_again && check.ended == Some(Ended::NoTests)) {
                standing.troubled.push(check);
            }
        }
        standing
    }
}
