use std::path::Path;
use std::sync::Arc;

use ade_core::forge::{
    Author, Check, Gate, Issue, IssueId, IssueLink, JobId, Joins, Kind, MendStand, Mending,
    Merging, Note, Outcome, Pr, PrId, PrState, Repo, Review, Rules, Standing, Thread, WhyOff,
};
use ade_core::{Lack, Scene, SessionId};
use ade_forge::{Body, Door, Doors, Draft, Marks, Read, Sought};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::Context;

use super::road::{Place, Way};
use crate::cockpit::{Cockpit, GitView, PanelTab, pretended};

const ADDRESS: &str = "git@github.com:harbor/app.git";
pub(super) const NUMBER: u64 = 42;
const HEAD: &str = "3f9c2ab7d1e04c55";
const BRANCH: &str = "fix/currency-picker-default";
const RUN: u64 = 7_741;
const COMMITS: u32 = 3;
const ISSUE: &str = "#12";
const ASKED_THERE: &str = "The picker forgets the last currency";
const LOG: &str = "test\tflutter test\t2026-12-22T09:14:02.1Z 00:41 +212: test/expenses/currency_picker_test.dart
test\tflutter test\t2026-12-22T09:14:03.4Z 00:42 +212 -1: the picker opens on the last currency [E]
test\tflutter test\t2026-12-22T09:14:03.4Z   Expected: 'KZT'
test\tflutter test\t2026-12-22T09:14:03.4Z     Actual: 'EUR'
test\tflutter test\t2026-12-22T09:14:03.4Z   package:matcher                                    expect
test\tflutter test\t2026-12-22T09:14:03.4Z   test/expenses/currency_picker_test.dart 48:5       main.<fn>
test\tflutter test\t2026-12-22T09:14:09.8Z 00:48 +231 -1: Some tests failed.
test\tflutter test\t2026-12-22T09:14:09.9Z ##[error]Process completed with exit code 1.
";

struct Pretend(Scene, Way);

impl Doors for Pretend {
    fn door(&self, _kind: Kind) -> Result<Arc<dyn Door>, Lack> {
        Ok(Arc::new(Pretend(self.0, self.1.clone())))
    }

    fn is_in_the_history(&self, _root: &Path, _sha: &str) -> bool {
        true
    }
}

fn ago(minutes: i64) -> DateTime<Utc> {
    Scene::held_at() - TimeDelta::minutes(minutes)
}

fn check(name: &str, job: u64, outcome: Outcome, seconds: i64) -> Check {
    let began = ago(12);
    let has_failed = outcome == Outcome::Failed;
    Check {
        name: name.to_owned(),
        group: "ci".to_owned(),
        outcome,
        job: Some(JobId { run: RUN, job }),
        link: None,
        failed_step: has_failed.then(|| "flutter test".to_owned()),
        began_at: Some(began),
        ended_at: Some(began + TimeDelta::seconds(seconds)),
    }
}

impl Pretend {
    fn pr(&self, id: &PrId) -> Pr {
        let test = match self.0 {
            Scene::PrFailed | Scene::PrMends | Scene::PrStopped => Outcome::Failed,
            Scene::Road if self.1.stands_at() < Place::Proven => Outcome::Runs,
            _ => Outcome::Passed,
        };
        let is_asked = self.0 == Scene::PrTalk;
        let is_on_the_road = self.0 == Scene::Road;
        let is_merged = match is_on_the_road {
            true => self.1.stands_at() == Place::Merged,
            false => self.0 == Scene::PrMerged,
        };
        Pr {
            id: id.clone(),
            url: id.page(),
            title: "Currency picker remembers the last choice".to_owned(),
            state: match is_merged {
                true => PrState::Merged,
                false => PrState::Open,
            },
            is_draft: false,
            head: match is_on_the_road {
                true => pretended().to_string(),
                false => HEAD.to_owned(),
            },
            branch: BRANCH.to_owned(),
            base: "main".to_owned(),
            from_a_fork: false,
            joins: Joins::Yes,
            gate: Gate::Open,
            held_by: None,
            review: match is_asked {
                true => Review::ChangesRequested,
                false => Review::NotNeeded,
            },
            asked_by: is_asked.then(|| "maria".to_owned()).into_iter().collect(),
            checks: vec![
                check("test", 1, test, 220),
                check("analyze", 2, Outcome::Passed, 64),
                check("build android", 3, Outcome::Passed, 311),
                check("build ios", 4, Outcome::Passed, 402),
            ],
            open_threads: if is_asked { 2 } else { 0 },
            closes: Vec::new(),
            merged_as: None,
            commits: Vec::new(),
            commit_count: if is_on_the_road { 1 } else { 3 },
            files: if is_on_the_road { 3 } else { 4 },
            added: if is_on_the_road { 49 } else { 61 },
            removed: if is_on_the_road { 2 } else { 9 },
            changed_at: ago(1),
        }
    }
}

fn note(login: &str, standing: Standing, text: &str) -> Note {
    Note {
        author: Author {
            login: login.to_owned(),
            standing,
        },
        text: text.to_owned(),
        hid_something: false,
        url: None,
        at: ago(6),
    }
}

impl Door for Pretend {
    fn find(
        &self,
        repo: &Repo,
        _branch: &str,
        _is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack> {
        let is_there = match self.0 {
            Scene::PrForm | Scene::PrWayIn => false,
            Scene::Road => self.1.stands_at() >= Place::Checked,
            _ => true,
        };
        Ok(is_there.then(|| repo.pr(NUMBER)).into_iter().collect())
    }

    fn read(&self, pr: &PrId, _known: Option<&Marks>) -> Result<Read<Pr>, Lack> {
        Ok(Read::New(self.pr(pr), Marks::default()))
    }

    fn threads(&self, _pr: &PrId) -> Result<Vec<Thread>, Lack> {
        let thread = |id: &str, path: &str, line, note| Thread {
            id: id.to_owned(),
            path: Some(path.to_owned()),
            line: Some(line),
            is_outdated: false,
            is_resolved: false,
            notes: vec![note],
        };
        let maria = note(
            "maria",
            Standing::Insider,
            "Two trips with the same name share a key here. Take the id of the trip.",
        );
        let devon = note(
            "devon",
            Standing::Outsider,
            "On a tablet the picker still opens on the first row.",
        );
        let picker = "lib/expenses/currency_picker.dart";
        Ok(vec![
            thread("one", "lib/trips/trip_preferences.dart", 24, maria),
            thread("two", picker, 33, devon),
        ])
    }

    fn log(&self, _pr: &PrId, _job: JobId) -> Result<Vec<u8>, Lack> {
        Ok(LOG.as_bytes().to_vec())
    }

    fn rules(&self, _repo: &Repo) -> Result<Rules, Lack> {
        if self.0 == Scene::PrWayIn {
            return Err(Lack::NoSignIn);
        }
        Ok(Rules {
            ways: vec![Merging::Squash, Merging::Merge],
            usual: Merging::Squash,
            may_merge: true,
            base: "main".to_owned(),
            deletes_branch: false,
            is_fork: false,
        })
    }

    fn create(&self, repo: &Repo, _draft: &Draft) -> Result<PrId, Lack> {
        self.1.comes_to(Place::Checked);
        Ok(repo.pr(NUMBER))
    }

    fn merge(&self, _pr: &PrId, _way: Merging, _seen: &str) -> Result<(), Lack> {
        self.1.comes_to(Place::Merged);
        Ok(())
    }

    fn run_again(&self, _pr: &PrId, _jobs: &[JobId]) -> Result<(), Lack> {
        Ok(())
    }

    fn delete_branch(&self, _repo: &Repo, _branch: &str, _seen: &str) -> Result<(), Lack> {
        Ok(())
    }

    fn issues(&self, _repo: &Repo, _sought: &Sought) -> Result<Vec<Issue>, Lack> {
        Ok(Vec::new())
    }

    fn issue(&self, _repo: &Repo, _number: u64) -> Result<(Issue, Body), Lack> {
        Err(Lack::NotSeen { account: None })
    }

    fn close_issue(&self, _repo: &Repo, _number: u64) -> Result<(), Lack> {
        Ok(())
    }

    fn comment(&self, _repo: &Repo, _issue: u64, _text: &str) -> Result<(), Lack> {
        Ok(())
    }
}

pub(super) fn has_an_address(view: &mut GitView) {
    view.repo = Repo::at(ADDRESS);
}

pub(super) fn sent(view: &mut GitView) {
    let branch = view.snapshot.branch.clone().unwrap_or_default();
    view.snapshot.upstream = Some(format!("origin/{branch}"));
    view.snapshot.head = Some(HEAD.to_owned());
    view.snapshot.files.clear();
    view.files.clear();
    view.unmerged = COMMITS;
    has_an_address(view);
}

fn mend_of(scene: Scene) -> Option<MendStand> {
    match scene {
        Scene::PrMends => Some(MendStand::Fixes {
            nth: 2,
            checks: vec!["test".to_owned()],
        }),
        Scene::PrStopped => Some(MendStand::Stopped(WhyOff::ThreeTries)),
        _ => None,
    }
}

pub(super) fn follow((scene, way): (Scene, Way), cockpit: &mut Cockpit, cx: &mut Context<Cockpit>) {
    cockpit.follow_prs(Arc::new(Pretend(scene, way)), cx);
    let pr = Repo::at(ADDRESS).map(|repo| repo.pr(NUMBER));
    let mending = pr.zip(mend_of(scene));
    cockpit.stages_a_mend(mending.map(|(pr, stand)| Mending {
        pr,
        head: Some(HEAD.to_owned()),
        stand,
    }));
    if matches!(scene, Scene::PrGreen | Scene::PrWayIn) {
        cockpit.stages_a_commit_sent_nowhere(cx);
    }
    cockpit.show_panel(PanelTab::Changes, cx);
}

pub(super) fn began_from_an_issue(
    session: SessionId,
    cockpit: &mut Cockpit,
    cx: &mut Context<Cockpit>,
) {
    let Some(id) = IssueId::named(ISSUE, Repo::at(ADDRESS).as_ref()) else {
        return;
    };
    let link = IssueLink {
        id,
        title: ASKED_THERE.to_owned(),
        closed_at: None,
        told_at: None,
    };
    cockpit.links_an_issue(session, link, cx);
}
