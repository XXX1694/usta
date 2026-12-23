use std::ops::Range;
use std::path::PathBuf;

use ade_git::{History, Part};

use super::makers::Makers;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Agent {
    pub(super) folder: PathBuf,
    pub(super) busy: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Live {
    pub(super) folder: PathBuf,
    pub(super) by_agent: bool,
    pub(super) lane: u16,
    pub(super) rows: Range<usize>,
    pub(super) dots: Range<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Places {
    pub(super) lines: Vec<Live>,
    pub(super) perches: Vec<usize>,
}

pub(super) fn places(history: &History, agents: &[Agent], makers: &Makers) -> Places {
    let mut places = Places::default();
    let is_made = |at: usize| {
        let commit = history.commit(at);
        commit.is_some_and(|commit| makers.contains_key(&commit.id))
    };
    for tip in 0..history.len() {
        for name in history.names(tip) {
            let Some(folder) = name.folder.as_deref() else {
                continue;
            };
            let here = |agent: &&Agent| history.home_of(&agent.folder) == Some(folder);
            let mut at_work = agents.iter().filter(here).peekable();
            let is_somebody = at_work.peek().is_some();
            let own = own_part(history, tip);
            if at_work.any(|agent| agent.busy) {
                let mut newest = std::iter::once(tip).chain(own.iter().copied());
                places.perches.extend(newest.find(|at| is_made(*at)));
            }
            let mut stretch = |by_agent: bool, is_part: &dyn Fn(usize) -> bool| {
                let lines = stretches(history, &own, is_part);
                places.lines.extend(lines.map(|(lane, rows, dots)| Live {
                    folder: folder.to_owned(),
                    by_agent,
                    lane,
                    rows,
                    dots,
                }));
            };
            stretch(false, &|_| true);
            if is_somebody {
                stretch(true, &is_made);
            }
        }
    }
    places.perches.sort_unstable();
    places.perches.dedup();
    places
}

fn first_parent(history: &History, at: usize) -> Option<usize> {
    let commit = history.commit(at)?;
    history.place_of(*commit.parents.first()?)
}

fn own_part(history: &History, tip: usize) -> Vec<usize> {
    let ends = history.own_part_ends(tip);
    let line = std::iter::successors(Some(tip), |at| first_parent(history, *at));
    line.take_while(|at| *at < ends).collect()
}

type Stretch = (u16, Range<usize>, Range<usize>);

fn stretches<'a>(
    history: &'a History,
    own: &'a [usize],
    is_part: &'a dyn Fn(usize) -> bool,
) -> impl Iterator<Item = Stretch> + 'a {
    let goes_on = move |one: &usize, next: &usize| {
        is_part(*one) == is_part(*next) && history.lane(*one) == history.lane(*next)
    };
    let parts = own.chunk_by(goes_on).filter(move |part| is_part(part[0]));
    parts.map(move |part| {
        let (first, last) = (part[0], part[part.len() - 1]);
        let lane = history.lane(last);
        let mut below = history.lines(last).iter();
        let runs = below.any(|line| line.lane == lane && line.part == Part::Below);
        let ends = first_parent(history, last).filter(|_| runs).unwrap_or(last);
        (lane, first..ends + 1, first..last + 1)
    })
}

#[cfg(test)]
mod tests {
    use ade_core::SessionId;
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

    fn made(history: &History, rows: &[usize]) -> Makers {
        let maker = SessionId::new();
        let commits = rows.iter().filter_map(|at| history.commit(*at));
        commits.map(|commit| (commit.id, maker)).collect()
    }

    fn login() -> History {
        let mut sample = Sample::by("Usta");
        let root = sample.commit("root", 1, &[]);
        let base = sample.commit("base", 2, &[root]);
        let first = sample.commit("first", 3, &[base]);
        let main = sample.commit("main", 4, &[base]);
        let second = sample.commit("second", 5, &[first]);
        let tip = sample.commit("tip", 6, &[second]);
        sample.here("main", main, "/work/app");
        sample.worktree("usta/login", tip, "/work/slot-1");
        at_work(sample)
    }

    fn by_agents(places: &Places) -> Vec<(Range<usize>, Range<usize>)> {
        let lines = places.lines.iter().filter(|line| line.by_agent);
        lines
            .map(|line| (line.rows.clone(), line.dots.clone()))
            .collect()
    }

    #[test]
    fn the_line_of_an_agent_is_lit_from_its_newest_commit_to_where_it_left() {
        let history = login();
        let busy = [agent("/work/slot-1", true)];
        let found = places(&history, &busy, &made(&history, &[0, 1, 3]));
        assert_eq!(found.perches, [0]);
        assert_eq!(by_agents(&found), [(0..5, 0..4)]);
        assert_eq!(found.lines[0].lane, 1);
    }

    #[test]
    fn a_commit_of_a_person_is_never_the_agents() {
        let history = login();
        let busy = [agent("/work/slot-1", true), agent("/work/app", true)];
        let nobody = places(&history, &busy, &Makers::new());
        assert!(by_agents(&nobody).is_empty() && nobody.perches.is_empty());
        let between = places(&history, &busy, &made(&history, &[1]));
        assert_eq!(between.perches, [1], "the eagle sits on its own commit");
        assert_eq!(by_agents(&between), [(1..4, 1..2)], "and only that is lit");
    }

    #[test]
    fn an_agent_perches_once_and_only_while_it_works() {
        let mut sample = Sample::by("Usta");
        let root = sample.commit("root", 1, &[]);
        sample.here("main", root, "/work/app");
        sample.worktree("usta/one", root, "/work/slot-1");
        sample.worktree("usta/two", root, "/work/slot-2");
        let history = at_work(sample);
        let makers = made(&history, &[0]);
        let both = [agent("/work/slot-1", true), agent("/work/slot-2", true)];
        let found = places(&history, &both, &makers);
        assert_eq!(found.perches, [0]);
        assert!(found.lines.is_empty(), "nothing of their own yet");
        let rests = [agent("/work/slot-1", false)];
        assert!(places(&history, &rests, &makers).perches.is_empty());
    }
}
