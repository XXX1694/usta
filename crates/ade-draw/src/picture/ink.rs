use std::str::FromStr;

use svgtypes::Color;

use crate::model::Picture;

pub(super) const INK: &str = "#ededed";
pub(super) const INKS: [&str; 2] = ["fill", "color"];

const HARDLY: usize = 2_000;
const OF_THE_COLOUR: &str = "currentcolor";
const NO_INK: [&str; 3] = ["none", "context-fill", "context-stroke"];
pub(super) const DARK: f32 = 0.16;

enum Ink {
    Absent,
    Named(Color),
    Unread,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sight {
    pub all: usize,
    pub painted: usize,
    pub seen: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub taken: usize,
    pub unseen: usize,
    pub edges: usize,
    pub lost: usize,
    pub gained: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Judged {
    pub sight: Sight,
    pub lit: Option<Picture>,
    pub is_black_in_parts: bool,
}

impl Judged {
    pub fn as_written(sight: Sight) -> Self {
        Self {
            sight,
            lit: None,
            is_black_in_parts: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub why: String,
    pub passes: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Nothing,
    Hardly,
    Well,
}

impl Sight {
    pub fn seen(self) -> Seen {
        if self.painted * HARDLY < self.all.max(1) {
            Seen::Nothing
        } else if self.seen * HARDLY < self.all {
            Seen::Hardly
        } else {
            Seen::Well
        }
    }

    pub fn wants_the_ink_of_the_page(self, lit: Sight, change: Change) -> bool {
        if lit.seen() != Seen::Well {
            return false;
        }
        match self.seen() {
            Seen::Nothing => false,
            Seen::Hardly => true,
            Seen::Well => change.shows_what_was_black(self.all),
        }
    }
}

impl Change {
    fn shows_what_was_black(self, all: usize) -> bool {
        let is_black = self.taken * HARDLY >= all && self.unseen * 10 >= self.taken * 9;
        let hides_nothing = self.lost * 50 <= self.edges;
        let shows_as_much_again = self.gained >= self.edges && self.gained * HARDLY >= all;
        is_black && hides_nothing && shows_as_much_again
    }

    pub fn leaves_black_parts(self, all: usize) -> bool {
        let is_black = self.unseen * HARDLY >= all && self.unseen * 2 >= self.taken;
        is_black && self.gained * HARDLY >= all
    }
}

fn ink(value: &str, colour: Option<&str>) -> Ink {
    let low = value.trim().to_ascii_lowercase();
    if NO_INK.contains(&low.as_str()) || low.starts_with("url(") {
        return Ink::Absent;
    }
    if low == OF_THE_COLOUR {
        return colour.map_or(Ink::Unread, |colour| ink(colour, None));
    }
    match Color::from_str(&low) {
        Ok(Color { alpha: 0, .. }) => Ink::Absent,
        Ok(named) => Ink::Named(named),
        Err(_) => Ink::Unread,
    }
}

fn bright(ink: Color) -> f32 {
    let part = |part: u8, weight: f32| f32::from(part) * weight;
    (part(ink.red, 0.3) + part(ink.green, 0.59) + part(ink.blue, 0.11)) / 255.0
}

fn of_the_page(ink: Ink) -> Option<String> {
    match ink {
        Ink::Absent => None,
        Ink::Unread => Some(INK.to_owned()),
        Ink::Named(named) if bright(named) >= DARK => None,
        Ink::Named(Color { alpha: 255, .. }) => Some(INK.to_owned()),
        Ink::Named(named) => Some(format!("{INK}{:02x}", named.alpha)),
    }
}

fn named(head: &str, ink: &str) -> Option<(usize, usize)> {
    let named = format!(" {ink}=\"");
    let from = head.find(&named)? + named.len();
    Some((from, from + head[from..].find('"')?))
}

impl Picture {
    pub fn in_the_ink_of_the_page(&self) -> Option<Picture> {
        let (written, rest) = self.svg.split_at(self.svg.find('>')?);
        let colour = named(written, "color").map(|(from, till)| &written[from..till]);
        let mut head = written.to_owned();
        let mut is_changed = false;
        for name in INKS {
            let Some((from, till)) = named(&head, name) else {
                continue;
            };
            if let Some(lit) = of_the_page(ink(&head[from..till], colour)) {
                head.replace_range(from..till, &lit);
                is_changed = true;
            }
        }
        is_changed.then(|| Picture {
            svg: head + rest,
            width: self.width,
            height: self.height,
        })
    }
}

pub(super) fn brightness(value: &str) -> Option<f32> {
    match ink(value, None) {
        Ink::Named(named) => Some(bright(named)),
        Ink::Absent | Ink::Unread => None,
    }
}

#[cfg(test)]
mod tests;
