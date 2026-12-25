const ESCAPE: u8 = 0x1b;
const BELL: u8 = 0x07;
const CANCELS: [u8; 2] = [0x18, 0x1a];
const MOST_KEPT: usize = 1024 * 1024;
const A_TITLE_NOBODY_KNOWS: &[u8] = b"\x1b]x";
const BEGINS: usize = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Within {
    #[default]
    Nothing,
    Letter(u8),
    Escape,
    Command,
    Title,
    Text,
}

#[derive(Debug, Default)]
pub(crate) struct Boundary {
    within: Within,
    begun: Vec<u8>,
    is_cut: bool,
}

fn letter(byte: u8) -> Within {
    match byte {
        0xc2..=0xdf => Within::Letter(1),
        0xe0..=0xef => Within::Letter(2),
        0xf0..=0xf4 => Within::Letter(3),
        _ => Within::Nothing,
    }
}

impl Within {
    fn then(self, byte: u8) -> Self {
        if byte == ESCAPE {
            return Within::Escape;
        }
        if CANCELS.contains(&byte) {
            return Within::Nothing;
        }
        match (self, byte) {
            (Within::Nothing, _) => letter(byte),
            (Within::Letter(left), 0x80..=0xbf) if left > 1 => Within::Letter(left - 1),
            (Within::Letter(_), 0x80..=0xbf) => Within::Nothing,
            (Within::Letter(_), _) => letter(byte),
            (Within::Escape, b'[') => Within::Command,
            (Within::Escape, b']') => Within::Title,
            (Within::Escape, b'P' | b'X' | b'^' | b'_') => Within::Text,
            (Within::Escape, 0x30..=0x7e) | (Within::Command, 0x40..=0x7e) => Within::Nothing,
            (Within::Title, BELL) => Within::Nothing,
            (still, _) => still,
        }
    }
}

impl Boundary {
    pub(crate) fn passes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            let before = self.within;
            self.within = before.then(*byte);
            let begins = match self.within {
                Within::Nothing => {
                    self.begun.clear();
                    continue;
                }
                Within::Escape => *byte == ESCAPE,
                Within::Letter(_) => {
                    !matches!(before, Within::Letter(left) if left > 1)
                        || !matches!(byte, 0x80..=0xbf)
                }
                _ => false,
            };
            if begins {
                self.begun.clear();
                self.is_cut = false;
            }
            if !self.is_cut {
                self.begun.push(*byte);
            }
            if self.begun.len() > MOST_KEPT {
                self.cuts();
            }
        }
    }

    fn cuts(&mut self) {
        self.is_cut = true;
        self.begun.truncate(BEGINS);
        if self.within == Within::Title {
            self.begun = A_TITLE_NOBODY_KNOWS.to_vec();
        }
        self.begun.shrink_to_fit();
    }

    pub(crate) fn begun(&self) -> &[u8] {
        &self.begun
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Emulator, GridSize};

    #[test]
    fn a_string_that_never_ends_is_not_kept_for_ever() {
        for begins in ["\x1bP", "\x1b]0;", "\x1b]52;c;", "\x1b["] {
            let size = GridSize::new(40, 5);
            let mut first = Emulator::new(size);
            first.feed(format!("before{begins}"));
            for _ in 0..40 {
                first.feed("1".repeat(64 * 1024));
            }
            let replay = first.replay();
            assert!(replay.len() < 1024, "{begins:?}: {}", replay.len());
            let mut second = Emulator::new(size);
            second.feed(&replay);
            for emulator in [&mut first, &mut second] {
                emulator.feed("still inside\x07\x1b\\ after");
            }
            assert_eq!(second.whole_text(), first.whole_text(), "{begins:?}");
        }
    }

    fn left_after(bytes: &[u8]) -> Vec<u8> {
        let mut boundary = Boundary::default();
        for byte in bytes {
            boundary.passes(std::slice::from_ref(byte));
        }
        let mut at_once = Boundary::default();
        at_once.passes(bytes);
        assert_eq!(at_once.begun(), boundary.begun());
        boundary.begun().to_vec()
    }

    #[test]
    fn only_what_is_not_finished_is_left() {
        for whole in [
            "plain",
            "ж你🦀",
            "\x1b[1;31mred",
            "\x1b]0;title\x07",
            "\x1b]0;title\x1b\\",
            "\x1bPq text\x1b\\",
            "\x1b(0",
            "\x1b7",
            "\x1b[12\x18done",
        ] {
            assert!(left_after(whole.as_bytes()).is_empty(), "{whole:?}");
        }
        for (bytes, left) in [
            (&b"abc\x1b"[..], &b"\x1b"[..]),
            (b"abc\x1b[1;3", b"\x1b[1;3"),
            (b"\x1b]0;half a title", b"\x1b]0;half a title"),
            (b"\x1b]0;title\x1b", b"\x1b"),
            (b"\x1b(", b"\x1b("),
            (b"a\xf0\x9f\xa6", b"\xf0\x9f\xa6"),
            (b"\xd0", b"\xd0"),
            (b"\xd0\xe4\xbd", b"\xe4\xbd"),
        ] {
            assert_eq!(left_after(bytes), left);
        }
    }
}
