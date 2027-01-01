use crate::model::Picture;

pub(super) const INK: &str = "#ededed";
pub(super) const INKS: [&str; 2] = ["fill", "color"];

const HARDLY: usize = 2_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sight {
    pub all: usize,
    pub painted: usize,
    pub seen: usize,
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

    pub fn shows_far_more_than(self, other: Sight) -> bool {
        self.seen() == Seen::Well && self.seen >= other.seen * 2
    }
}

impl Picture {
    pub fn in_the_ink_of_the_page(&self) -> Option<Picture> {
        let (head, rest) = self.svg.split_at(self.svg.find('>')?);
        let mut head = head.to_owned();
        let mut is_changed = false;
        for ink in INKS {
            let named = format!(" {ink}=\"");
            let Some(from) = head.find(&named).map(|at| at + named.len()) else {
                continue;
            };
            let till = from + head[from..].find('"')?;
            if &head[from..till] != INK {
                head.replace_range(from..till, INK);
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
    let value = value.trim().to_ascii_lowercase();
    if value == "black" {
        return Some(0.0);
    }
    let hex = value.strip_prefix('#')?;
    let digits: Vec<u32> = hex
        .chars()
        .map(|it| it.to_digit(16))
        .collect::<Option<_>>()?;
    let part = |ix: usize| match digits.len() {
        3 | 4 => Some(digits[ix] * 17),
        6 | 8 => Some(digits[ix * 2] * 16 + digits[ix * 2 + 1]),
        _ => None,
    };
    let (red, green, blue) = (part(0)?, part(1)?, part(2)?);
    Some((red as f32 * 0.3 + green as f32 * 0.59 + blue as f32 * 0.11) / 255.0)
}
