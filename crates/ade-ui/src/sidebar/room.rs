use std::collections::HashMap;
use std::hash::Hash;
use std::time::Instant;

use crate::motion::turned_at;
use crate::tokens::motion::{LEAVES, OPENS};

pub(crate) trait Placed: Clone {
    type Place: Copy + Eq + Hash;

    fn place(&self) -> Self::Place;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stay {
    Stands,
    Comes(Instant),
    Leaves(Instant),
}

impl Stay {
    fn is_over(self, now: Instant) -> bool {
        match self {
            Self::Stands => false,
            Self::Comes(since) => now.saturating_duration_since(since) >= OPENS,
            Self::Leaves(since) => now.saturating_duration_since(since) >= LEAVES,
        }
    }

    fn back(self, now: Instant) -> Self {
        match self {
            Self::Leaves(since) => Self::Comes(turned_at(true, Some(since), now)),
            other => other,
        }
    }

    fn away(self, now: Instant) -> Self {
        match self {
            Self::Stands => Self::Leaves(now),
            Self::Comes(since) => Self::Leaves(turned_at(false, Some(since), now)),
            leaving => leaving,
        }
    }
}

struct Held<T> {
    line: T,
    stay: Stay,
}

pub(crate) struct Block<T> {
    pub(crate) lines: Vec<T>,
    pub(crate) stay: Stay,
}

pub(crate) struct Rooms<T> {
    held: Vec<Held<T>>,
}

impl<T> Default for Rooms<T> {
    fn default() -> Self {
        Self { held: Vec::new() }
    }
}

fn in_order(places: &[Option<usize>]) -> Vec<Option<usize>> {
    let mut ends: Vec<usize> = Vec::new();
    let mut before = vec![None; places.len()];
    for (at, place) in places.iter().enumerate().filter(|(_, it)| it.is_some()) {
        let length = ends.partition_point(|end| places[*end] < *place);
        before[at] = length.checked_sub(1).map(|shorter| ends[shorter]);
        match ends.get_mut(length) {
            Some(end) => *end = at,
            None => ends.push(at),
        }
    }
    let mut kept = vec![None; places.len()];
    let mut next = ends.last().copied();
    while let Some(at) = next {
        kept[at] = places[at];
        next = before[at];
    }
    kept
}

impl<T: Placed> Rooms<T> {
    pub(crate) fn settle(&mut self, lines: Vec<T>, moves: bool, now: Instant) {
        let was = std::mem::take(&mut self.held);
        if !moves || was.is_empty() {
            let stands = |line| Held {
                line,
                stay: Stay::Stands,
            };
            self.held = lines.into_iter().map(stands).collect();
            return;
        }
        let mut known: HashMap<T::Place, usize> = HashMap::new();
        for (at, held) in was.iter().enumerate() {
            let stays = !matches!(held.stay, Stay::Leaves(_));
            if stays || !known.contains_key(&held.line.place()) {
                known.insert(held.line.place(), at);
            }
        }
        let places: Vec<Option<usize>> = lines
            .iter()
            .map(|line| known.get(&line.place()).copied())
            .collect();
        let mut was = was.into_iter().enumerate().peekable();
        let mut held = Vec::with_capacity(lines.len());
        for (line, kept) in lines.into_iter().zip(in_order(&places)) {
            let mut stay = Stay::Comes(now);
            if let Some(kept) = kept {
                while let Some((at, old)) = was.next_if(|(at, _)| *at <= kept) {
                    if at == kept {
                        stay = old.stay.back(now);
                    } else {
                        held.push(old.gone(now));
                    }
                }
            }
            held.push(Held { line, stay });
        }
        held.extend(was.map(|(_, old)| old.gone(now)));
        for it in &mut held {
            if matches!(it.stay, Stay::Comes(_)) && it.stay.is_over(now) {
                it.stay = Stay::Stands;
            }
        }
        held.retain(|it| !it.stay.is_over(now));
        self.held = held;
    }

    pub(crate) fn stands(&self, is_it: impl Fn(&T) -> bool) -> bool {
        let mut held = self.held.iter();
        held.any(|it| !matches!(it.stay, Stay::Leaves(_)) && is_it(&it.line))
    }

    pub(crate) fn blocks(&self) -> Vec<Block<T>> {
        let mut blocks: Vec<Block<T>> = Vec::new();
        for held in &self.held {
            match blocks.last_mut().filter(|block| block.stay == held.stay) {
                Some(block) => block.lines.push(held.line.clone()),
                None => blocks.push(Block {
                    lines: vec![held.line.clone()],
                    stay: held.stay,
                }),
            }
        }
        blocks
    }
}

impl<T> Held<T> {
    fn gone(self, now: Instant) -> Self {
        Self {
            stay: self.stay.away(now),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const HALF: Duration = Duration::from_millis(80);

    impl Placed for char {
        type Place = char;

        fn place(&self) -> char {
            *self
        }
    }

    fn lines(names: &str) -> Vec<char> {
        names.chars().collect()
    }

    fn told(rooms: &Rooms<char>) -> String {
        let blocks = rooms.blocks();
        let words = blocks.iter().map(|block| {
            let names: String = block.lines.iter().collect();
            match block.stay {
                Stay::Stands => names,
                Stay::Comes(_) => format!("+{names}"),
                Stay::Leaves(_) => format!("-{names}"),
            }
        });
        words.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn what_comes_opens_as_one_and_what_goes_leaves_its_room_for_a_while() {
        let start = Instant::now();
        let mut rooms = Rooms::default();
        rooms.settle(lines("ad"), true, start);
        assert_eq!(told(&rooms), "ad", "the first look does not move");
        rooms.settle(lines("abcd"), true, start);
        assert_eq!(told(&rooms), "a +bc d");
        rooms.settle(lines("abcd"), true, start + OPENS);
        assert_eq!(told(&rooms), "abcd");
        let later = start + OPENS * 2;
        rooms.settle(lines("ade"), true, later);
        assert_eq!(told(&rooms), "a -bc d +e");
        rooms.settle(lines("ade"), true, later + OPENS);
        assert_eq!(told(&rooms), "ade");
    }

    #[test]
    fn a_line_that_changes_its_place_leaves_one_and_takes_the_other() {
        let start = Instant::now();
        let mut rooms = Rooms::default();
        rooms.settle(lines("abcd"), true, start);
        rooms.settle(lines("dabc"), true, start);
        assert_eq!(told(&rooms), "+d abc -d");
        assert!(rooms.stands(|name| *name == 'd') && !rooms.stands(|name| *name == 'e'));
        rooms.settle(lines("dabc"), true, start + OPENS);
        assert_eq!(told(&rooms), "dabc");
    }

    #[test]
    fn what_comes_back_half_way_goes_on_from_there() {
        let start = Instant::now();
        let mut rooms = Rooms::default();
        rooms.settle(lines("ab"), true, start);
        rooms.settle(lines("a"), true, start);
        rooms.settle(lines("ab"), true, start + HALF);
        let Stay::Comes(since) = rooms.held[1].stay else {
            panic!("it comes back");
        };
        assert!(since < start + HALF, "part of the way is done already");
        rooms.settle(lines("ab"), false, start + HALF);
        assert_eq!(told(&rooms), "ab", "without motion all stands");
    }
}
