use std::ops::Range;
use std::path::{Path, PathBuf};

use ade_git::{History, Part};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Agent {
    pub(super) folder: PathBuf,
    pub(super) busy: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Live {
    pub(super) folder: PathBuf,
    pub(super) at_work: bool,
    pub(super) lane: u16,
    pub(super) rows: Range<usize>,
    pub(super) dots: Range<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Places {
    pub(super) lines: Vec<Live>,
    pub(super) perches: Vec<usize>,
}

pub(super) fn places(history: &History, agents: &[Agent]) -> Places {
    let mut places = Places::default();
    for tip in 0..history.len() {
        for name in history.names(tip) {
            let Some(folder) = name.folder.as_deref() else {
                continue;
            };
            let here = |agent: &&Agent| history.home_of(&agent.folder) == Some(folder);
            let mut at_work = agents.iter().filter(here).peekable();
            let is_somebody = at_work.peek().is_some();
            if at_work.any(|agent| agent.busy) && places.perches.last() != Some(&tip) {
                places.perches.push(tip);
            }
            own_lines(history, tip, folder, is_somebody, &mut places.lines);
        }
    }
    places
}

fn own_lines(history: &History, tip: usize, folder: &Path, at_work: bool, lines: &mut Vec<Live>) {
    let ends = history.own_part_ends(tip);
    let (mut from, mut at) = (tip, tip);
    while at < ends {
        let lane = history.lane(at);
        let next = history
            .commit(at)
            .and_then(|commit| history.place_of(*commit.parents.first()?));
        let stays = next.is_some_and(|next| next < ends && history.lane(next) == lane);
        if !stays {
            let mut below = history.lines(at).iter();
            let runs = below.any(|line| line.lane == lane && line.part == Part::Below);
            let last = next.filter(|_| runs).unwrap_or(at);
            lines.push(Live {
                folder: folder.to_owned(),
                at_work,
                lane,
                rows: from..last + 1,
                dots: from..at + 1,
            });
        }
        let Some(next) = next else {
            return;
        };
        if !stays {
            from = next;
        }
        at = next;
    }
}

#[cfg(test)]
mod tests {
    use ade_git::View;

    use super::*;
    use crate::commits::sample::Sample;

    fn agent(folder: &str, busy: bool) -> Agent {
        Agent {
            folder: folder.into(),
            busy,
        }
    }

    fn at_work(sample: Sample) -> History {
        let folders = ["/work/slot-1", "/work/slot-2"];
        let view = View {
            at_work: folders.map(PathBuf::from).to_vec(),
            ..View::of_every_branch()
        };
        sample.log().seen(&view, None)
    }

    #[test]
    fn the_line_of_an_agent_is_lit_from_its_tip_to_where_it_left() {
        let mut sample = Sample::by("Usta");
        let root = sample.commit("root", 1, &[]);
        let base = sample.commit("base", 2, &[root]);
        let first = sample.commit("first", 3, &[base]);
        let main = sample.commit("main", 4, &[base]);
        let tip = sample.commit("tip", 5, &[first]);
        sample.here("main", main, "/work/app");
        sample.worktree("usta/login", tip, "/work/slot-1");
        let history = at_work(sample);
        let found = places(&history, &[agent("/work/slot-1", true)]);
        assert_eq!(found.perches, [0]);
        let [line] = found.lines.as_slice() else {
            panic!("main has nothing of its own: {:?}", found.lines);
        };
        assert_eq!(line.lane, 1);
        assert_eq!(line.dots, 0..3, "the last commit of its own is in row 2");
        assert_eq!(line.rows, 0..3, "it turns into the line of main there");
        assert!(line.at_work);
    }

    #[test]
    fn an_agent_perches_once_and_only_while_it_works() {
        let mut sample = Sample::by("Usta");
        let root = sample.commit("root", 1, &[]);
        sample.here("main", root, "/work/app");
        sample.worktree("usta/one", root, "/work/slot-1");
        sample.worktree("usta/two", root, "/work/slot-2");
        let history = at_work(sample);
        let both = [agent("/work/slot-1", true), agent("/work/slot-2", true)];
        assert_eq!(places(&history, &both).perches, [0]);
        assert!(
            places(&history, &both).lines.is_empty(),
            "nothing of their own yet"
        );
        let rests = [agent("/work/slot-1", false)];
        assert!(places(&history, &rests).perches.is_empty());
    }
}
