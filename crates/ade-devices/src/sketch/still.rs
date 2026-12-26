use super::{Part, Sketch};
use crate::live::Area;

const NEAR: f32 = 0.003;

fn is_near(one: Area, other: Area) -> bool {
    let sides = [
        (one.left, other.left),
        (one.top, other.top),
        (one.width, other.width),
        (one.height, other.height),
    ];
    sides
        .into_iter()
        .all(|(one, other)| (one - other).abs() <= NEAR)
}

fn away(one: Area, other: Area) -> f32 {
    let (one, other) = (one.center(), other.center());
    (one.x - other.x).abs() + (one.y - other.y).abs()
}

fn is_the_same(one: &Part, other: &Part) -> bool {
    one.role == other.role && one.name == other.name && one.id == other.id
}

impl Sketch {
    fn private_areas(&self) -> Vec<Area> {
        let private = self.parts.iter().filter(|part| part.is_private);
        private.map(|part| part.area).collect()
    }

    pub fn hides_nothing(&self) -> bool {
        !self.parts.iter().any(|part| part.is_private)
    }

    pub fn hides_the_same_as(&self, other: &Self) -> bool {
        let (mine, others) = (self.private_areas(), other.private_areas());
        let mut pairs = mine.iter().zip(&others);
        mine.len() == others.len() && pairs.all(|(one, other)| is_near(*one, *other))
    }

    pub fn found_again_in(&self, later: &Self, at: usize) -> Option<usize> {
        let part = self.parts.get(at)?;
        if at == 0 {
            return Some(0);
        }
        let known = later.parts.iter().enumerate().skip(1);
        let known = known.filter(|(_, other)| is_the_same(part, other));
        let nearest = known.min_by(|(_, one), (_, other)| {
            away(part.area, one.area).total_cmp(&away(part.area, other.area))
        });
        nearest.map(|(at, _)| at)
    }

    pub fn stands_still_in(&self, later: &Self, at: usize) -> Option<usize> {
        let again = self.found_again_in(later, at)?;
        let stands = is_near(self.parts[at].area, later.parts[again].area);
        (stands && self.hides_the_same_as(later)).then_some(again)
    }
}
