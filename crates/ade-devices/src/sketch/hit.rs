use super::{Part, Sketch};
use crate::live::{Area, Place};

const PRESSED: [&str; 8] = [
    "button", "link", "tab", "switch", "checkbox", "radio", "menuitem", "option",
];
const MOST_INSIDE: usize = 3;

fn holds(area: Area, place: Place) -> bool {
    let across = area.left..=area.left + area.width;
    let down = area.top..=area.top + area.height;
    across.contains(&place.x) && down.contains(&place.y)
}

fn extent(part: &Part) -> f32 {
    part.area.width * part.area.height
}

impl Sketch {
    pub fn at(&self, place: Place) -> Option<usize> {
        let under = self.parts.iter().enumerate();
        let under = under.filter(|(_, part)| holds(part.area, place));
        let nearest = under.max_by(|(one, first), (other, second)| {
            let above = first.paint.cmp(&second.paint);
            let smaller = extent(second).total_cmp(&extent(first));
            above.then(smaller).then(one.cmp(other))
        });
        nearest.map(|(at, _)| self.what_is_pressed(at))
    }

    fn what_is_pressed(&self, at: usize) -> usize {
        let pressed = self.around(at).into_iter().find(|outer| {
            let role = self.parts[*outer].role.as_str();
            PRESSED.contains(&role) && self.count_inside(*outer) <= MOST_INSIDE
        });
        pressed.unwrap_or(at)
    }

    fn around(&self, at: usize) -> Vec<usize> {
        let next = |at: &usize| self.parts.get(*at)?.parent;
        std::iter::successors(next(&at), next).collect()
    }

    fn count_inside(&self, at: usize) -> usize {
        let parts = 0..self.parts.len();
        parts
            .filter(|part| self.around(*part).contains(&at))
            .count()
    }

    fn children(&self, of: usize) -> Vec<usize> {
        let parts = self.parts.iter().enumerate();
        let mine = parts.filter(|(_, part)| part.parent == Some(of));
        mine.map(|(at, _)| at).collect()
    }

    pub fn outer(&self, at: usize) -> Option<usize> {
        self.parts.get(at)?.parent
    }

    pub fn inner(&self, at: usize) -> Option<usize> {
        self.children(at).first().copied()
    }

    pub fn beside(&self, at: usize, by: isize) -> Option<usize> {
        let row = self.children(self.outer(at)?);
        let here = row.iter().position(|known| *known == at)?;
        row.get(here.checked_add_signed(by)?).copied()
    }

    pub fn holders(&self, at: usize) -> Vec<&Part> {
        let mut around = self.around(at);
        around.reverse();
        around.into_iter().map(|at| &self.parts[at]).collect()
    }

    pub fn neighbours(&self, at: usize) -> Vec<&Part> {
        let beside = [self.beside(at, -1), self.beside(at, 1)];
        beside
            .into_iter()
            .flatten()
            .map(|at| &self.parts[at])
            .collect()
    }
}
