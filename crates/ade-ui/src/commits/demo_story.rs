use std::path::{Path, PathBuf};

use ade_core::time;
use ade_git::{CommitId, Log, NameKind};

use super::sample::Sample;
use super::show::project_at_work;
use crate::cockpit::{pretended, pretended_merge};

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const PLACE: &str = "/demo";

pub(super) struct Story {
    pub(super) log: Log,
    pub(super) by_agents: Vec<CommitId>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Since<'a> {
    pub(super) made: Option<(&'a str, &'a str)>,
    pub(super) is_merged: bool,
}

struct Teller {
    sample: Sample,
    by_agents: Vec<CommitId>,
    tips: Vec<(String, CommitId)>,
    now: i64,
}

pub(super) fn folder_of(branch: &str) -> PathBuf {
    Path::new(PLACE).join(branch)
}

pub(super) fn story_of(project: &str, since: Since<'_>) -> Story {
    match project {
        "harbor_app" => harbor(since),
        "atlas-web" => atlas(),
        "ledger-api" => ledger(),
        "pulse-ios" => pulse(),
        _ => Story {
            log: project_at_work(),
            by_agents: Vec::new(),
        },
    }
}

impl Teller {
    fn new() -> Self {
        Self {
            sample: Sample::by("Dana Ospan"),
            by_agents: Vec::new(),
            tips: Vec::new(),
            now: time::now().timestamp(),
        }
    }

    fn commit(&mut self, subject: &str, ago: i64, parents: &[CommitId]) -> CommitId {
        self.sample.commit(subject, self.now - ago, parents)
    }

    fn agent(&mut self, branch: &str, from: CommitId, told: &[(&str, i64)]) {
        let mut tip = from;
        for (subject, ago) in told {
            tip = self.commit(subject, *ago, &[tip]);
            self.by_agents.push(tip);
        }
        self.tips.push((branch.to_owned(), tip));
    }

    fn goes_on(&mut self, main: CommitId, since: Since<'_>) -> CommitId {
        let Some((branch, message)) = since.made else {
            return main;
        };
        let at = self.tips.iter().position(|(known, _)| known == branch);
        let before = at.map_or(main, |at| self.tips.remove(at).1);
        let tip = pretended();
        self.sample.commit_called(tip, message, self.now, &[before]);
        self.tips.push((branch.to_owned(), tip));
        if !since.is_merged {
            return main;
        }
        let merge = pretended_merge();
        let subject = format!("merge: {branch}");
        self.sample
            .commit_called(merge, &subject, self.now + 1, &[main, tip]);
        merge
    }

    fn ends(mut self, main: CommitId, on_the_server: CommitId) -> Story {
        for (branch, tip) in std::mem::take(&mut self.tips) {
            self.sample.worktree(&branch, tip, folder_of(&branch));
        }
        self.sample.here("main", main, folder_of("main"));
        self.sample.on_the_server("main", on_the_server);
        Story {
            log: self.sample.log(),
            by_agents: self.by_agents,
        }
    }
}

fn harbor(since: Since<'_>) -> Story {
    let mut told = Teller::new();
    let start = told.commit("Start the app", 40 * DAY, &[]);
    let trips = told.commit("feat: trips and expenses", 9 * DAY, &[start]);
    told.sample.written_by("Timur Akhmet");
    let count = told.commit("fix(totals): count every item", 5 * DAY, &[trips]);
    told.sample.written_by("Dana Ospan");
    let words = told.commit("docs: say what this is", 4 * DAY, &[trips]);
    let test = told.commit("test(totals): an empty trip", 3 * DAY, &[count]);
    let merged = told.commit("merge: the totals", 2 * DAY, &[words, test]);
    told.sample.name(NameKind::Tag, "v1.0", merged);
    let money = told.commit("feat: other currencies", 20 * HOUR, &[merged]);
    let guide = told.commit("docs: how to run it", 50 * MINUTE, &[money]);
    told.agent(
        "fix/currency-picker-default",
        guide,
        &[("test(trips): the last currency of a trip", 6 * MINUTE)],
    );
    told.agent(
        "feature/biometric-unlock",
        guide,
        &[
            ("feat(auth): a port for biometrics", 4 * MINUTE),
            ("test(auth): a phone without a finger", 2 * MINUTE),
        ],
    );
    let main = told.goes_on(guide, since);
    told.ends(main, money)
}

fn atlas() -> Story {
    let mut told = Teller::new();
    let start = told.commit("Start the site", 60 * DAY, &[]);
    let list = told.commit("feat(invoices): the list", 12 * DAY, &[start]);
    let pay = told.commit("feat(payments): record a payment", 3 * DAY, &[list]);
    let speed = told.commit("perf: load the charts later", 5 * HOUR, &[pay]);
    told.agent(
        "feature/invoice-table",
        speed,
        &[("feat(invoices): columns keep their width", 3 * MINUTE)],
    );
    told.ends(speed, speed)
}

fn ledger() -> Story {
    let mut told = Teller::new();
    let start = told.commit("Start the service", 90 * DAY, &[]);
    let post = told.commit("feat: transfers between accounts", 14 * DAY, &[start]);
    let logs = told.commit("chore: logs as JSON", 2 * DAY, &[post]);
    let pool = told.commit("fix: give the connection back", 7 * HOUR, &[logs]);
    told.agent(
        "feature/idempotency-keys",
        pool,
        &[("feat(transfers): a table of keys", 2 * MINUTE)],
    );
    told.ends(pool, logs)
}

fn pulse() -> Story {
    let mut told = Teller::new();
    let start = told.commit("Start the app", 30 * DAY, &[]);
    let rings = told.commit("feat: rings on the Home Screen", 6 * DAY, &[start]);
    let widget = told.commit("fix(widget): reload after a sync", 95 * MINUTE, &[rings]);
    let merged = told.commit("merge: the widget", 80 * MINUTE, &[rings, widget]);
    told.ends(merged, merged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ade_git::View;

    #[test]
    fn every_project_of_the_demo_tells_a_story_of_its_own() {
        let mut starts = Vec::new();
        for (project, branches) in [
            (
                "harbor_app",
                &["feature/biometric-unlock", "fix/currency-picker-default"][..],
            ),
            ("atlas-web", &["feature/invoice-table"][..]),
            ("ledger-api", &["feature/idempotency-keys"][..]),
            ("pulse-ios", &[][..]),
        ] {
            let story = story_of(project, Since::default());
            let view = View {
                open: branches.first().map(|branch| folder_of(branch)),
                at_work: branches.iter().map(|branch| folder_of(branch)).collect(),
                ..View::default()
            };
            let history = story.log.seen(&view, None);
            for branch in branches {
                let named = |at: usize| history.names(at).iter().any(|name| name.text == *branch);
                let tip = (0..history.commits().len()).find(|at| named(*at));
                let tip = tip
                    .and_then(|at| history.commit(at))
                    .map(|commit| commit.id);
                assert!(
                    tip.is_some_and(|tip| story.by_agents.contains(&tip)),
                    "{project}: {branch}"
                );
            }
            starts.push(history.commit(0).map(|commit| commit.subject.to_string()));
        }
        let all = starts.len();
        starts.sort();
        starts.dedup();
        assert_eq!(starts.len(), all);
    }

    #[test]
    fn a_commit_of_the_person_comes_on_top_of_the_same_story() {
        let seen = |story: Story| {
            let view = View {
                at_work: vec![folder_of("feature/face-id")],
                ..View::of_every_branch()
            };
            story.log.seen(&view, None)
        };
        let since = |is_merged| Since {
            made: Some(("feature/face-id", "Face ID")),
            is_merged,
        };
        let before = seen(story_of("harbor_app", Since::default()));
        let after = seen(story_of("harbor_app", since(false)));
        assert_eq!(after.len(), before.len() + 1);
        assert_eq!(after.commit(0).map(|commit| commit.id), Some(pretended()));
        assert_eq!(after.names(0)[0].text, "feature/face-id");
        let merged = seen(story_of("harbor_app", since(true)));
        assert_eq!(merged.len(), after.len() + 1);
        assert!(merged.commit(0).is_some_and(|commit| commit.is_merge()));
    }
}
