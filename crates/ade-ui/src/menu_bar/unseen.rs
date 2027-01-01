use std::io::Write as _;
use std::sync::mpsc::Receiver;

use ade_core::time;
use ade_host::Roll;
use tokio::sync::mpsc::UnboundedSender;

use super::says::{Line, Press, Says};

pub const PRESSES: &str = "USTA_MENU_BAR_PRESSES";
pub const DARK: &str = "dark";
pub const RULE: &str = "---";
pub const END: &str = ".";
pub const BY_APPKIT: &str = "drawn-by:appkit";
pub const BY_ITSELF: &str = "drawn-by:usta";
const BETWEEN: char = '\n';

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn {
    Rule,
    Words {
        words: String,
        is_inner: bool,
        is_pressable: bool,
    },
}

impl From<&Line> for Drawn {
    fn from(line: &Line) -> Self {
        match line {
            Line::Rule => Drawn::Rule,
            Line::Words {
                words,
                is_inner,
                press,
            } => Drawn::Words {
                words: words.clone(),
                is_inner: *is_inner,
                is_pressable: press.is_some(),
            },
        }
    }
}

impl Drawn {
    pub fn told(&self) -> String {
        match self {
            Drawn::Rule => RULE.to_owned(),
            Drawn::Words {
                words,
                is_inner,
                is_pressable,
            } => {
                let sign = if *is_pressable { '>' } else { ' ' };
                let depth = if *is_inner { "    " } else { " " };
                format!("{sign}{depth}{words}")
            }
        }
    }

    fn is_the_button(&self, wished: &str) -> bool {
        matches!(self, Drawn::Words { words, is_pressable: true, .. } if words == wished)
    }
}

pub fn head(says: &Says) -> String {
    match says.is_dark() {
        true => DARK.to_owned(),
        false => format!("{} | {}", says.count(), says.tip),
    }
}

#[cfg(target_os = "macos")]
mod drawing {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::NSMenu;

    use super::super::native::{self, Hand};
    use super::{Drawn, Press, Roll, Says, UnboundedSender};

    pub(super) struct Board {
        real: Option<(Retained<Hand>, Retained<NSMenu>)>,
        plain: super::Plain,
    }

    impl Board {
        pub(super) fn new(tells: UnboundedSender<Press>) -> Self {
            let real = MainThreadMarker::new().map(|mtm| {
                let hand = Hand::new(tells.clone(), mtm);
                let menu = native::menu_of(&hand);
                (hand, menu)
            });
            Self {
                real,
                plain: super::Plain::new(tells),
            }
        }

        pub(super) fn is_drawn_by(&self) -> &'static str {
            match self.real {
                Some(_) => super::BY_APPKIT,
                None => super::BY_ITSELF,
            }
        }

        pub(super) fn draws(&mut self, roll: Roll) -> (Says, Vec<Drawn>) {
            let Some((hand, menu)) = &self.real else {
                return self.plain.draws(roll);
            };
            let says = hand.takes(roll);
            hand.lays_out(menu);
            let drawn = native::drawn(menu).into_iter();
            (says, drawn.map(|(drawn, _)| drawn).collect())
        }

        pub(super) fn presses(&self, at: usize) {
            let Some((_, menu)) = &self.real else {
                return self.plain.presses(at);
            };
            if let Some((_, item)) = native::drawn(menu).get(at) {
                native::presses(item);
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod drawing {
    pub(super) use super::Plain as Board;
}

struct Plain {
    tells: UnboundedSender<Press>,
    laid: Says,
}

impl Plain {
    fn new(tells: UnboundedSender<Press>) -> Self {
        Self {
            tells,
            laid: Says::default(),
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn is_drawn_by(&self) -> &'static str {
        BY_ITSELF
    }

    fn draws(&mut self, roll: Roll) -> (Says, Vec<Drawn>) {
        self.laid = Says::of(&roll, time::now());
        let drawn = self.laid.lines.iter().map(Drawn::from).collect();
        (self.laid.clone(), drawn)
    }

    fn presses(&self, at: usize) {
        if let Some(press) = self.laid.press(at).cloned() {
            let _ = self.tells.send(press);
        }
    }
}

fn tells(says: &Says, drawn: &[Drawn]) {
    let mut lines = vec![head(says)];
    lines.extend(drawn.iter().map(Drawn::told));
    lines.push(END.to_owned());
    let mut out = std::io::stderr().lock();
    let _ = writeln!(out, "{}", lines.join("\n"));
}

pub(super) fn burns(rolls: &Receiver<Roll>, tells_of_a_press: UnboundedSender<Press>) {
    let wished = std::env::var(PRESSES).unwrap_or_default();
    let mut wished = wished.split(BETWEEN).filter(|name| !name.is_empty());
    let mut next = wished.next();
    let mut board = drawing::Board::new(tells_of_a_press);
    let _ = writeln!(std::io::stderr().lock(), "{}", board.is_drawn_by());
    while let Ok(roll) = rolls.recv() {
        let (says, drawn) = board.draws(roll);
        tells(&says, &drawn);
        let found = next.and_then(|name| drawn.iter().position(|it| it.is_the_button(name)));
        if let Some(at) = found {
            board.presses(at);
            next = wished.next();
        }
    }
}
