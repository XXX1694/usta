use std::fmt::Write as _;

use alacritty_terminal::term::cell::{Cell, Flags, Hyperlink};
use alacritty_terminal::vte::ansi::{Color, NamedColor};

const SHOWN: [(Flags, &str); 11] = [
    (Flags::BOLD, "1"),
    (Flags::DIM, "2"),
    (Flags::ITALIC, "3"),
    (Flags::UNDERLINE, "4"),
    (Flags::DOUBLE_UNDERLINE, "4:2"),
    (Flags::UNDERCURL, "4:3"),
    (Flags::DOTTED_UNDERLINE, "4:4"),
    (Flags::DASHED_UNDERLINE, "4:5"),
    (Flags::INVERSE, "7"),
    (Flags::HIDDEN, "8"),
    (Flags::STRIKEOUT, "9"),
];

#[derive(Clone, PartialEq, Eq)]
struct Look {
    ink: Color,
    paper: Color,
    line: Option<Color>,
    flags: Flags,
    link: Option<Hyperlink>,
}

impl Look {
    fn of(cell: &Cell) -> Self {
        let shown = SHOWN
            .iter()
            .fold(Flags::empty(), |all, (flag, _)| all | *flag);
        Self {
            ink: cell.fg,
            paper: cell.bg,
            line: cell.underline_color(),
            flags: cell.flags & shown,
            link: cell.hyperlink(),
        }
    }
}

impl Default for Look {
    fn default() -> Self {
        Self::of(&Cell::default())
    }
}

#[derive(Default)]
pub(super) struct Pen {
    written: String,
    look: Look,
}

fn number_of(color: Color, base: u16) -> Option<String> {
    let bright = base + 60;
    match color {
        Color::Named(NamedColor::Foreground | NamedColor::Background) => None,
        Color::Named(name) => match name as u16 {
            dark @ 0..8 => Some((base + dark).to_string()),
            light @ 8..16 => Some((bright + light - 8).to_string()),
            _ => None,
        },
        Color::Indexed(index) => Some(format!("{};5;{index}", base + 8)),
        Color::Spec(color) => {
            let (red, green, blue) = (color.r, color.g, color.b);
            Some(format!("{};2;{red};{green};{blue}", base + 8))
        }
    }
}

impl Pen {
    pub(super) fn say(&mut self, words: &str) {
        self.written.push_str(words);
    }

    pub(super) fn sign(&mut self, sign: char) {
        self.written.push(sign);
    }

    pub(super) fn rests(&mut self) {
        self.turns_to(Look::default());
    }

    pub(super) fn looks_like(&mut self, cell: &Cell) {
        self.turns_to(Look::of(cell));
    }

    fn turns_to(&mut self, look: Look) {
        if look == self.look {
            return;
        }
        if look.link != self.look.link {
            match &look.link {
                Some(link) => {
                    let (id, uri) = (link.id(), link.uri());
                    let _ = write!(self.written, "\x1b]8;id={id};{uri}\x1b\\");
                }
                None => self.say("\x1b]8;;\x1b\\"),
            }
        }
        self.say("\x1b[0");
        for (flag, number) in SHOWN {
            if look.flags.contains(flag) {
                let _ = write!(self.written, ";{number}");
            }
        }
        let numbers = [
            number_of(look.ink, 30),
            number_of(look.paper, 40),
            look.line.and_then(|color| number_of(color, 50)),
        ];
        for number in numbers.into_iter().flatten() {
            let _ = write!(self.written, ";{number}");
        }
        self.sign('m');
        self.look = look;
    }

    pub(super) fn done(self) -> Vec<u8> {
        self.written.into_bytes()
    }
}
