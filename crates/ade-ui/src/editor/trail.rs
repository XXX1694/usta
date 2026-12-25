use std::path::{Path, PathBuf};

const LONGEST: usize = 100;
const NEAR: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub path: PathBuf,
    pub line: usize,
    pub byte: usize,
}

#[derive(Debug, Default)]
pub struct Trail {
    back: Vec<Stop>,
    ahead: Vec<Stop>,
}

impl Stop {
    fn is_near(&self, other: &Self) -> bool {
        self.path == other.path && self.line.abs_diff(other.line) <= NEAR
    }

    fn is_here(&self, other: &Self) -> bool {
        self.path == other.path && self.line == other.line
    }
}

fn put(stops: &mut Vec<Stop>, stop: Stop) {
    stops.pop_if(|last| last.is_near(&stop));
    stops.push(stop);
    if stops.len() > LONGEST {
        stops.remove(0);
    }
}

fn step(from: &mut Vec<Stop>, to: &mut Vec<Stop>, here: Option<Stop>) -> Option<Stop> {
    let mut next = from.pop()?;
    while let Some(here) = &here
        && next.is_here(here)
    {
        next = from.pop()?;
    }
    if let Some(here) = here {
        put(to, here);
    }
    Some(next)
}

impl Trail {
    pub fn leaves(&mut self, from: Stop) {
        self.ahead.clear();
        put(&mut self.back, from);
    }

    pub fn goes_back(&mut self, here: Option<Stop>) -> Option<Stop> {
        step(&mut self.back, &mut self.ahead, here)
    }

    pub fn goes_ahead(&mut self, here: Option<Stop>) -> Option<Stop> {
        step(&mut self.ahead, &mut self.back, here)
    }

    pub fn moves(&mut self, from: &Path, to: &Path) {
        let stops = self.back.iter_mut().chain(&mut self.ahead);
        for stop in stops.filter(|stop| stop.path == from) {
            to.clone_into(&mut stop.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(path: &str, line: usize) -> Stop {
        Stop {
            path: path.into(),
            line,
            byte: 0,
        }
    }

    #[test]
    fn a_way_is_walked_back_and_ahead_again() {
        let mut trail = Trail::default();
        trail.leaves(at("a", 10));
        trail.leaves(at("b", 50));
        let here = at("c", 1);
        assert_eq!(trail.goes_back(Some(here.clone())), Some(at("b", 50)));
        assert_eq!(trail.goes_back(Some(at("b", 50))), Some(at("a", 10)));
        assert_eq!(trail.goes_back(Some(at("a", 10))), None);
        assert_eq!(trail.goes_ahead(Some(at("a", 10))), Some(at("b", 50)));
        assert_eq!(trail.goes_ahead(Some(at("b", 50))), Some(here));
    }

    #[test]
    fn a_new_way_forgets_the_old_one_and_near_places_are_one() {
        let mut trail = Trail::default();
        trail.leaves(at("a", 10));
        trail.leaves(at("a", 12));
        assert_eq!(trail.goes_back(Some(at("b", 1))), Some(at("a", 12)));
        trail.leaves(at("a", 40));
        assert_eq!(trail.goes_ahead(Some(at("c", 1))), None);
        trail.moves(Path::new("a"), Path::new("z"));
        assert_eq!(trail.goes_back(Some(at("c", 1))), Some(at("z", 40)));
        assert_eq!(trail.goes_back(Some(at("z", 41))), None);
    }

    #[test]
    fn a_leap_of_two_lines_is_taken_back_too() {
        let mut trail = Trail::default();
        trail.leaves(at("a", 90));
        trail.leaves(at("a", 3));
        assert_eq!(trail.goes_back(Some(at("a", 1))), Some(at("a", 3)));
        assert_eq!(trail.goes_back(Some(at("a", 3))), Some(at("a", 90)));
    }
}
