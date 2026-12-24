use std::ops::Range;
use std::path::PathBuf;

use ade_git::{History, Standing};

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
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Places {
    pub(super) lines: Vec<Live>,
    pub(super) served_from: Option<usize>,
}

pub(super) fn served_from(history: &History) -> Option<usize> {
    let head = history.place_of(history.head()?)?;
    let mut line = std::iter::successors(Some(head), |at| first_parent(history, *at));
    let at = line.find(|at| history.standing(*at) != Standing::OnlyHere)?;
    let is_seen = history.has_server() && at != head;
    (is_seen && history.standing(at) == Standing::Shared).then_some(at)
}

pub(super) fn places(history: &History, agents: &[Agent], makers: &Makers) -> Places {
    let mut places = Places {
        lines: Vec::new(),
        served_from: served_from(history),
    };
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
            let is_busy = agents.iter().filter(here).any(|agent| agent.busy);
            let own = own_part(history, tip);
            let mut stretch = |by_agent: bool, is_part: &dyn Fn(usize) -> bool| {
                let lines = stretches(history, &own, is_part);
                places.lines.extend(lines.map(|(lane, rows)| Live {
                    folder: folder.to_owned(),
                    by_agent,
                    lane,
                    rows,
                }));
            };
            stretch(false, &|_| true);
            if is_busy {
                stretch(true, &is_made);
            }
        }
    }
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

type Stretch = (u16, Range<usize>);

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
        (history.lane(last), first..last + 1)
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

    fn by_agents(places: &Places) -> Vec<(usize, usize)> {
        let lines = places.lines.iter().filter(|line| line.by_agent);
        lines.map(|line| (line.rows.start, line.rows.end)).collect()
    }

    #[test]
    fn the_line_of_an_agent_is_lit_from_its_newest_commit_to_its_first() {
        let history = login();
        let busy = [agent("/work/slot-1", true)];
        let found = places(&history, &busy, &made(&history, &[0, 1, 3]));
        assert_eq!(by_agents(&found), [(0, 4)]);
        assert_eq!(found.lines[0].lane, 1);
    }

    #[test]
    fn a_commit_of_a_person_is_never_the_agents() {
        let history = login();
        let busy = [agent("/work/slot-1", true), agent("/work/app", true)];
        let nobody = places(&history, &busy, &Makers::new());
        assert!(by_agents(&nobody).is_empty());
        let between = places(&history, &busy, &made(&history, &[1]));
        assert_eq!(by_agents(&between), [(1, 2)], "only that is lit");
    }

    #[test]
    fn a_line_is_lit_only_while_its_agent_works() {
        let history = login();
        let makers = made(&history, &[0, 1, 3]);
        let rests = [agent("/work/slot-1", false), agent("/work/slot-2", true)];
        assert!(by_agents(&places(&history, &rests, &makers)).is_empty());
        let both = [agent("/work/slot-1", false), agent("/work/slot-1", true)];
        assert_eq!(by_agents(&places(&history, &both, &makers)).len(), 1);
    }

    #[test]
    fn the_line_says_once_where_the_server_begins() {
        let told = |pushed: usize| {
            let mut sample = Sample::by("Usta");
            let mut line = vec![sample.commit("root", 1, &[])];
            for (before, seconds) in (2..6).enumerate() {
                line.push(sample.commit("more", seconds, &[line[before]]));
            }
            sample.here("main", line[4], "/work/app");
            if let Some(tip) = line.get(pushed) {
                sample.on_the_server("main", *tip);
            }
            places(&at_work(sample), &[], &Makers::new()).served_from
        };
        assert_eq!(told(1), Some(3), "from here down");
        assert_eq!(told(4), None, "everything is there");
        assert_eq!(told(9), None, "there is no server");
    }
}
