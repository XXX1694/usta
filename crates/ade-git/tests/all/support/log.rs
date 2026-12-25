use std::collections::BTreeSet;
use std::io::Write;
use std::ops::Deref;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;

use ade_git::{History, Log, MOST_LANES, NameKind, Part, View, log_after, read_log};

use super::git;

const IN_SIGHT: usize = 60;

pub type Edges = Vec<(String, BTreeSet<String>)>;

const EVERYTHING: [&str; 4] = [
    "--exclude=refs/stash",
    "--exclude=refs/notes/*",
    "--exclude=refs/replace/*",
    "--all",
];

pub struct Reading {
    pub log: Arc<Log>,
    pub view: View,
    pub history: History,
}

impl Deref for Reading {
    type Target = History;

    fn deref(&self) -> &History {
        &self.history
    }
}

impl Reading {
    pub fn of(log: Arc<Log>, view: View, before: Option<&History>) -> Self {
        let history = log.seen(&view, before);
        Self { log, view, history }
    }

    pub fn after(&self, root: &Path) -> Option<Self> {
        let log = log_after(root, &self.log).unwrap()?;
        let view = self.view.clone();
        Some(Self::of(Arc::new(log), view, Some(&self.history)))
    }
}

pub fn told_by_git(root: &Path) -> Edges {
    told_about(root, &EVERYTHING)
}

pub fn told_about(root: &Path, which: &[&str]) -> Edges {
    let mut args = vec!["-c", "core.commitGraph=false", "log"];
    args.extend(["--graph", "--date-order"]);
    args.extend(which);
    args.push("--format=%x01%H %P");
    git(root, &args)
        .lines()
        .filter_map(|line| line.split_once('\u{1}'))
        .map(|(_, ids)| {
            let mut ids = ids.split_whitespace().map(str::to_owned);
            (ids.next().unwrap(), ids.collect())
        })
        .collect()
}

pub fn drawn(history: &History) -> Edges {
    (0..history.len())
        .map(|at| {
            let below = history
                .lines(at)
                .iter()
                .filter(|line| line.part == Part::Below);
            let parents = below.filter_map(|line| arrives(history, at, line.lane));
            (id(history, at), parents.map(|to| id(history, to)).collect())
        })
        .collect()
}

fn arrives(history: &History, from: usize, lane: u16) -> Option<usize> {
    for at in from + 1..history.len() {
        if holds(history, at, lane, Part::Above) {
            return Some(at);
        }
        assert!(
            holds(history, at, lane.min(MOST_LANES), Part::Through),
            "the line of {} in lane {lane} breaks at row {at}",
            id(history, from)
        );
    }
    None
}

pub fn id(history: &History, at: usize) -> String {
    history.commit(at).unwrap().id.to_string()
}

pub fn read(root: &Path) -> Reading {
    look(root, View::of_every_branch())
}

pub fn look(root: &Path, view: View) -> Reading {
    Reading::of(read_log(root, |_| ()).unwrap(), view, None)
}

pub fn drawn_branches(history: &History) -> Vec<String> {
    let names = (0..history.len()).flat_map(|at| history.names(at));
    let mut names: Vec<String> = names
        .filter_map(|name| match name.kind {
            NameKind::Branch => Some(format!("refs/heads/{}", name.text)),
            NameKind::Server => Some(format!("refs/remotes/{}", name.text)),
            NameKind::Detached => Some(name.at.to_string()),
            NameKind::Tag => None,
        })
        .collect();
    names.sort_unstable();
    names
}

pub fn assert_told_of_its_branches(root: &Path, ours: &History) {
    let branches = drawn_branches(ours);
    let which: Vec<&str> = branches.iter().map(String::as_str).collect();
    assert_eq!(drawn(ours), told_about(root, &which), "{branches:?}");
    assert_no_dot_under_a_line(ours);
}

pub fn assert_same(root: &Path) -> Reading {
    let ours = read(root);
    assert_told(root, &ours);
    ours
}

pub fn assert_told(root: &Path, ours: &History) {
    let theirs = told_by_git(root);
    let drawn = drawn(ours);
    assert_eq!(drawn.len(), theirs.len(), "the number of commits");
    for (at, (ours, theirs)) in drawn.iter().zip(&theirs).enumerate() {
        assert_eq!(ours, theirs, "row {at}");
    }
}

pub fn assert_no_dot_under_a_line(history: &History) {
    for at in 0..history.len() {
        let dot = history.lane(at);
        let covered = history
            .lines(at)
            .iter()
            .any(|line| line.lane == dot && line.part == Part::Through);
        assert!(!covered, "a line runs over the dot of row {at}");
    }
}

pub fn assert_no_row_costs_more_than_the_lanes(history: &History) {
    assert!(history.width() <= MOST_LANES + 1);
    for at in 0..history.len() {
        let lines = history.lines(at).iter();
        let passing = lines.filter(|line| line.part == Part::Through).count();
        assert!(passing <= usize::from(MOST_LANES) + 1, "row {at}");
    }
}

fn holds(history: &History, at: usize, lane: u16, part: Part) -> bool {
    let mut lines = history.lines(at).iter();
    lines.any(|line| line.lane == lane && line.part == part)
}

pub fn assert_a_lane_rests_before_it_is_taken_again(history: &History) {
    for at in 0..history.len() {
        for lane in 1..history.width() {
            let goes_on = history.lane(at) == lane || holds(history, at, lane, Part::Through);
            if goes_on || !holds(history, at, lane, Part::Above) {
                continue;
            }
            let begins = holds(history, at, lane, Part::Below);
            let next = at + 1;
            let is_taken = next < history.len()
                && (history.lane(next) == lane || holds(history, next, lane, Part::Through));
            assert!(
                !begins && !is_taken,
                "another line goes on in lane {lane} right under row {at}"
            );
        }
    }
}

fn belongs_to_a_branch(history: &History, at: usize, lane: u16, below: usize) -> bool {
    let above = (0..at)
        .rev()
        .find(|at| holds(history, *at, lane, Part::Below));
    let first = history.commit(above.unwrap()).unwrap().parents[0];
    history.place_of(first) == Some(below)
}

pub fn assert_merges_meet_what_they_brought(history: &History) {
    for at in 0..history.len() {
        for line in history.lines(at) {
            let is_side = line.part == Part::Below && line.lane != history.lane(at);
            if !is_side || history.commit(at).unwrap().parents.len() < 2 {
                continue;
            }
            let Some(brought) = arrives(history, at, line.lane) else {
                continue;
            };
            let first = history.commit(at).unwrap().parents[0];
            let is_near = brought - at <= IN_SIGHT && history.place_of(first) != Some(brought);
            let ends_above = history.lane(brought) == line.lane
                && holds(history, at, line.lane, Part::Through)
                && belongs_to_a_branch(history, at, line.lane, brought);
            assert!(
                !(is_near && ends_above),
                "the merge of row {at} ends on the line above row {brought}"
            );
        }
    }
}

pub fn import(root: &Path, stream: &str) {
    let mut child = Command::new("/usr/bin/git")
        .arg("-C")
        .arg(root)
        .args(["fast-import", "--quiet", "--force"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stream.as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());
}

pub fn commit_later(root: &Path, from: &str, minutes: i64) -> String {
    let at = format!("{} +0000", 1_790_000_000 + minutes * 60);
    let output = Command::new("/usr/bin/git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Usta",
            "-c",
            "user.email=usta@example.invalid",
        ])
        .args(["commit-tree", "HEAD^{tree}", "-p", from, "-m", "new"])
        .env("GIT_COMMITTER_DATE", &at)
        .env("GIT_AUTHOR_DATE", &at)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub struct Script {
    text: String,
    next: usize,
    clock: i64,
}

impl Script {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            next: 1,
            clock: 1_700_000_000,
        }
    }

    pub fn commit(&mut self, branch: &str, subject: &str, parents: &[usize]) -> usize {
        self.clock += 60;
        self.commit_at(self.clock, branch, subject, parents)
    }

    pub fn commit_at(
        &mut self,
        seconds: i64,
        branch: &str,
        subject: &str,
        parents: &[usize],
    ) -> usize {
        let mark = self.next;
        self.next += 1;
        self.text.push_str(&format!(
            "commit refs/heads/{branch}\nmark :{mark}\n\
             committer Usta <usta@example.invalid> {seconds} +0000\n\
             data {}\n{subject}\n",
            subject.len()
        ));
        for (at, parent) in parents.iter().enumerate() {
            let word = if at == 0 { "from" } else { "merge" };
            self.text.push_str(&format!("{word} :{parent}\n"));
        }
        self.text.push('\n');
        mark
    }

    pub fn put_into(&self, root: &Path) {
        import(root, &self.text);
    }
}
