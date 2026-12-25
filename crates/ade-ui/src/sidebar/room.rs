use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

use gpui_kit::Pixels;

use crate::motion::{Edge, closing_since, opened, turned_at};
use crate::tokens::motion::{LEAVES, OPENS};

pub(crate) trait Placed: Clone {
    type Place: Copy + Eq + Hash;

    fn place(&self) -> Self::Place;

    fn room(&self) -> Pixels;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stay {
    Stands,
    Comes(Instant),
    Leaves(Instant),
    Moves(Instant),
}

impl Stay {
    fn is_over(self, now: Instant) -> bool {
        match self {
            Self::Stands => false,
            Self::Comes(since) => now.saturating_duration_since(since) >= OPENS,
            Self::Leaves(since) => now.saturating_duration_since(since) >= LEAVES,
            Self::Moves(since) => now.saturating_duration_since(since) >= OPENS,
        }
    }

    fn is_gone(self) -> bool {
        matches!(self, Self::Leaves(_) | Self::Moves(_))
    }

    pub(crate) fn share(self, now: Instant) -> f32 {
        match self {
            Self::Stands => 1.0,
            Self::Comes(since) => Edge::at(true, Some(since), now).opened,
            Self::Leaves(since) => Edge::at(false, Some(since), now).opened,
            Self::Moves(since) => 1.0 - opened(now.saturating_duration_since(since)),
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Travel<P> {
    pub(crate) place: P,
    from: Pixels,
    to: Pixels,
    since: Instant,
}

impl<P> Travel<P> {
    pub(crate) fn passed(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.since)
    }

    pub(crate) fn top(&self, now: Instant) -> Pixels {
        self.to + (self.from - self.to) * (1.0 - opened(self.passed(now)))
    }

    pub(crate) fn begins(&self) -> Pixels {
        self.from
    }

    pub(crate) fn ends(&self) -> Pixels {
        self.to
    }

    pub(crate) fn way(&self) -> Pixels {
        (self.from - self.to).abs()
    }
}

pub(crate) struct Block<T> {
    pub(crate) lines: Vec<T>,
    pub(crate) stay: Stay,
}

pub(crate) struct Rooms<T: Placed> {
    held: Vec<Held<T>>,
    travels: Vec<Travel<T::Place>>,
}

impl<T: Placed> Default for Rooms<T> {
    fn default() -> Self {
        Self {
            held: Vec::new(),
            travels: Vec::new(),
        }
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
        if !moves || self.held.is_empty() {
            let stands = |line| Held {
                line,
                stay: Stay::Stands,
            };
            self.held = lines.into_iter().map(stands).collect();
            self.travels.clear();
            return;
        }
        let tops = self.tops(now);
        let was = std::mem::take(&mut self.held);
        let mut known: HashMap<T::Place, usize> = HashMap::new();
        for (at, held) in was.iter().enumerate() {
            if !held.stay.is_gone() || !known.contains_key(&held.line.place()) {
                known.insert(held.line.place(), at);
            }
        }
        let places: Vec<Option<usize>> = lines
            .iter()
            .map(|line| known.get(&line.place()).copied())
            .collect();
        let order = in_order(&places);
        let begins = places.iter().zip(&order).zip(&lines);
        let begins = begins.filter_map(|((known, kept), line)| {
            let at = known.filter(|at| kept.is_none() && !was[*at].stay.is_gone())?;
            Some((line.place(), tops[at]))
        });
        let begins: Vec<(T::Place, Pixels)> = begins.collect();
        self.set_out(begins, &lines, now);
        let gone = |held: Held<T>| {
            let moves = self.travel(held.line.place()).is_some() && !held.stay.is_gone();
            match moves {
                true => Held {
                    stay: Stay::Moves(closing_since(held.stay.share(now), now)),
                    ..held
                },
                false => held.gone(now),
            }
        };
        let mut was = was.into_iter().enumerate().peekable();
        let mut held = Vec::with_capacity(lines.len());
        for (line, kept) in lines.into_iter().zip(order) {
            let mut stay = Stay::Comes(now);
            if let Some(kept) = kept {
                while let Some((at, old)) = was.next_if(|(at, _)| *at <= kept) {
                    if at == kept {
                        stay = old.stay.back(now);
                    } else {
                        held.push(gone(old));
                    }
                }
            }
            held.push(Held { line, stay });
        }
        held.extend(was.map(|(_, old)| gone(old)));
        for it in &mut held {
            if matches!(it.stay, Stay::Comes(_)) && it.stay.is_over(now) {
                it.stay = Stay::Stands;
            }
        }
        held.retain(|it| !it.stay.is_over(now));
        self.held = held;
    }

    fn set_out(&mut self, begins: Vec<(T::Place, Pixels)>, lines: &[T], now: Instant) {
        let drawn_at = |place| self.travel(place).map(|travel| travel.top(now));
        let fresh = begins.into_iter().map(|(place, top)| Travel {
            place,
            from: drawn_at(place).unwrap_or(top),
            to: top,
            since: now,
        });
        let fresh: Vec<Travel<T::Place>> = fresh.collect();
        self.travels.retain(|known| {
            let goes_on = known.passed(now) < OPENS;
            goes_on && fresh.iter().all(|travel| travel.place != known.place)
        });
        self.travels.extend(fresh);
        let mut top = Pixels::ZERO;
        let mut tops: HashMap<T::Place, Pixels> = HashMap::new();
        for line in lines {
            tops.insert(line.place(), top);
            top += line.room();
        }
        self.travels.retain_mut(|travel| {
            let to = tops.get(&travel.place);
            travel.to = to.copied().unwrap_or(travel.to);
            to.is_some()
        });
    }

    fn tops(&self, now: Instant) -> Vec<Pixels> {
        let mut top = Pixels::ZERO;
        let tops = self.held.iter().map(|held| {
            let here = top;
            top += held.line.room() * held.stay.share(now);
            here
        });
        tops.collect()
    }

    pub(crate) fn seen(&self, now: Instant) -> impl Iterator<Item = (&T, Pixels)> {
        let tops = self.tops(now);
        let seen = self.held.iter().zip(tops);
        let seen = seen.filter(|(held, _)| !held.stay.is_gone());
        seen.map(|(held, top)| (&held.line, top))
    }

    pub(crate) fn travel(&self, place: T::Place) -> Option<&Travel<T::Place>> {
        self.travels.iter().find(|travel| travel.place == place)
    }

    pub(crate) fn travellers(&self) -> impl Iterator<Item = (&T, &Travel<T::Place>)> {
        let held = self.held.iter().filter(|held| !held.stay.is_gone());
        held.filter_map(|held| Some((&held.line, self.travel(held.line.place())?)))
    }

    pub(crate) fn stands(&self, is_it: impl Fn(&T) -> bool) -> bool {
        let mut held = self.held.iter();
        held.any(|it| !it.stay.is_gone() && is_it(&it.line))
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
    use gpui_kit::px;

    use super::*;

    const HALF: Duration = Duration::from_millis(80);
    const FRAME: Duration = Duration::from_micros(16_667);

    impl Placed for char {
        type Place = char;

        fn place(&self) -> char {
            *self
        }

        fn room(&self) -> Pixels {
            px(10.)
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
                Stay::Moves(_) => format!("~{names}"),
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
    fn a_line_that_changes_its_place_goes_there_while_the_others_part() {
        let start = Instant::now();
        let mut rooms = Rooms::default();
        rooms.settle(lines("abcd"), true, start);
        rooms.settle(lines("dabc"), true, start);
        assert_eq!(told(&rooms), "+d abc ~d");
        assert!(rooms.stands(|name| *name == 'd') && !rooms.stands(|name| *name == 'e'));
        let travel = *rooms.travel('d').unwrap();
        let (sixth, eleventh) = (start + FRAME * 6, start + FRAME * 11);
        assert_eq!((travel.from, travel.to), (px(30.), px(0.)));
        assert!((f32::from(travel.top(sixth)) - 30. * 0.38).abs() < 0.5);
        assert!((f32::from(travel.top(eleventh)) - 30. * 0.11).abs() < 0.5);
        let whole: Pixels = rooms.held.iter().fold(px(0.), |whole, held| {
            whole + held.line.room() * held.stay.share(sixth)
        });
        assert!((f32::from(whole) - 40.).abs() < 0.01, "nothing below moves");
        rooms.settle(lines("dabc"), true, start + OPENS);
        assert_eq!(told(&rooms), "dabc");
        assert!(rooms.travel('d').is_none());
    }

    #[test]
    fn a_line_that_turns_back_goes_from_where_it_is() {
        let start = Instant::now();
        let mut rooms = Rooms::default();
        rooms.settle(lines("abcd"), true, start);
        rooms.settle(lines("dabc"), true, start);
        let turns = start + HALF;
        let seen = rooms.travel('d').unwrap().top(turns);
        rooms.settle(lines("abcd"), true, turns);
        let travel = rooms.travel('d').unwrap();
        assert_eq!((travel.from, travel.to), (seen, px(30.)));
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
