use crate::model::Picture;

pub(super) const INK: &str = "#ededed";
pub(super) const INKS: [&str; 2] = ["fill", "color"];

const HARDLY: usize = 2_000;
const NO_INK: [&str; 2] = ["none", "transparent"];
pub(super) const DARK: f32 = 0.16;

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
}

fn may_be_dark(value: &str) -> bool {
    let low = value.trim().to_ascii_lowercase();
    let is_an_ink = !NO_INK.contains(&low.as_str()) && !low.starts_with("url(");
    is_an_ink && brightness(value).is_none_or(|bright| bright < DARK)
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
            if may_be_dark(&head[from..till]) {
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
