use std::borrow::Cow;

const ESCAPE: u8 = 0x1b;
const BELL: u8 = 0x07;
const STRING_ENDS: u8 = 0x9c;
const CANCELS: [u8; 2] = [0x18, 0x1a];
const MOST_HELD: usize = 1024 * 1024;
const MOST_OPEN: usize = 4 * 1024;
const BEGINS: usize = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Within {
    #[default]
    Nothing,
    Letter(u8),
    Escape,
    Command,
    Title,
    Device,
    Text,
}

#[derive(Debug, Default)]
pub(crate) struct Boundary {
    within: Within,
    open: Vec<u8>,
    held: Vec<u8>,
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
            (Within::Escape, b'P') => Within::Device,
            (Within::Escape, b'X' | b'^' | b'_') => Within::Text,
            (Within::Escape, 0x30..=0x7e) | (Within::Command, 0x40..=0x7e) => Within::Nothing,
            (Within::Title, BELL) | (Within::Device, STRING_ENDS) => Within::Nothing,
            (still, _) => still,
        }
    }

    fn waits_for_its_end(self) -> bool {
        matches!(
            self,
            Within::Escape | Within::Title | Within::Device | Within::Text
        )
    }
}

impl Boundary {
    pub(crate) fn passes<'a>(&mut self, bytes: &'a [u8]) -> Cow<'a, [u8]> {
        let mut out = Vec::new();
        let mut plain = 0;
        for (at, byte) in bytes.iter().copied().enumerate() {
            let before = self.within;
            self.within = before.then(byte);
            let (waited, waits) = (before.waits_for_its_end(), self.within.waits_for_its_end());
            if waits && byte == ESCAPE {
                if waited {
                    self.releases(&mut out);
                } else {
                    out.extend_from_slice(&bytes[plain..at]);
                }
                self.open.clear();
            }
            if waited || waits {
                self.holds(byte);
            }
            if waited && !waits {
                self.releases(&mut out);
                plain = at + 1;
            }
            self.keeps_what_is_open(before, byte);
        }
        if self.within.waits_for_its_end() {
            return Cow::Owned(out);
        }
        if plain == 0 && out.is_empty() {
            return Cow::Borrowed(bytes);
        }
        out.extend_from_slice(&bytes[plain..]);
        Cow::Owned(out)
    }

    fn holds(&mut self, byte: u8) {
        if self.is_cut {
            return;
        }
        self.held.push(byte);
        if self.held.len() > MOST_HELD {
            self.held = Vec::new();
            self.is_cut = true;
        }
    }

    fn releases(&mut self, out: &mut Vec<u8>) {
        out.append(&mut self.held);
        self.is_cut = false;
    }

    fn keeps_what_is_open(&mut self, before: Within, byte: u8) {
        match (before, self.within) {
            (Within::Escape, Within::Command) => {
                self.open.clear();
                self.open.extend([ESCAPE, byte]);
            }
            (_, Within::Command) => self.open.push(byte),
            (Within::Letter(left), Within::Letter(_)) if left > 1 && is_a_rest(byte) => {
                self.open.push(byte);
            }
            (_, Within::Letter(_)) => {
                self.open.clear();
                self.open.push(byte);
            }
            _ => self.open.clear(),
        }
        if self.open.len() > MOST_OPEN {
            self.open.truncate(BEGINS);
        }
    }

    pub(crate) fn open(&self) -> &[u8] {
        &self.open
    }

    #[cfg(test)]
    pub(crate) fn held(&self) -> &[u8] {
        &self.held
    }
}

fn is_a_rest(byte: u8) -> bool {
    matches!(byte, 0x80..=0xbf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Emulator, GridSize};

    #[test]
    fn a_string_that_never_ends_is_neither_kept_nor_passed_on() {
        for begins in ["\x1bP", "\x1b]0;", "\x1b]52;c;", "\x1b_"] {
            let size = GridSize::new(40, 5);
            let mut first = Emulator::new(size);
            assert_eq!(
                *first.takes(format!("before{begins}").as_bytes()),
                *b"before"
            );
            for _ in 0..40 {
                let passed = first.takes("1".repeat(64 * 1024).as_bytes()).into_owned();
                assert_eq!(passed, b"", "{begins:?}");
            }
            assert!(first.held_back() < 1024 * 1024, "{begins:?}");
            assert_eq!(*first.takes(b"still inside\x1b\\ after"), *b"\x1b\\ after");
            assert_eq!(first.whole_text(), "before after", "{begins:?}");
        }
    }

    #[test]
    fn a_command_that_never_ends_is_passed_on_and_not_kept() {
        let size = GridSize::new(40, 5);
        let (mut first, mut second) = (Emulator::new(size), Emulator::new(size));
        first.feed("before\x1b[");
        for _ in 0..40 {
            first.feed("1".repeat(64 * 1024));
        }
        let replay = first.replay();
        assert!(replay.len() < 8 * 1024, "{}", replay.len());
        second.feed(&replay);
        for emulator in [&mut first, &mut second] {
            emulator.feed("m after");
        }
        assert_eq!(second.whole_text(), first.whole_text());
    }

    fn cut_anywhere(bytes: &[u8]) -> (Vec<u8>, Boundary) {
        let mut whole = Boundary::default();
        let expected = whole.passes(bytes).into_owned();
        for cut in 0..=bytes.len() {
            let mut boundary = Boundary::default();
            let mut passed = boundary.passes(&bytes[..cut]).into_owned();
            passed.extend_from_slice(&boundary.passes(&bytes[cut..]));
            assert_eq!(passed, expected, "cut at {cut} of {bytes:?}");
            assert_eq!(boundary.open(), whole.open());
            assert_eq!(boundary.held(), whole.held());
        }
        (expected, whole)
    }

    #[test]
    fn a_finished_text_passes_whole_wherever_it_is_cut() {
        for whole in [
            "plain",
            "ж你🦀",
            "a\x1b[1;31mred",
            "a\x1b]0;title\x07b",
            "a\x1b]0;title\x1b\\b",
            "\x1bPq text\x1b\\b",
            "\x1b(0b",
            "\x1b7",
            "\x1b[12\x18done",
            "\x1b]0;one\x1b]0;two\x07",
            "\x1b\x1b[1mbold",
        ] {
            let (passed, boundary) = cut_anywhere(whole.as_bytes());
            assert_eq!(passed, whole.as_bytes());
            assert!(boundary.open().is_empty() && boundary.held().is_empty());
        }
        let (passed, _) = cut_anywhere(b"\x1bPq\xd0\x9cplain");
        assert_eq!(passed, b"\x1bPq\xd0\x9cplain", "the library ends it here");
    }

    #[test]
    fn only_what_waits_for_its_end_is_held_back() {
        for (bytes, open, held) in [
            (&b"abc\x1b"[..], &b""[..], &b"\x1b"[..]),
            (b"abc\x1b[1;3", b"\x1b[1;3", b""),
            (b"a\x1b]0;half a title", b"", b"\x1b]0;half a title"),
            (b"\x1b]0;title\x1b", b"", b"\x1b"),
            (b"\x1b(", b"", b"\x1b("),
            (b"a\xf0\x9f\xa6", b"\xf0\x9f\xa6", b""),
            (b"\xd0", b"\xd0", b""),
            (b"\xd0\xe4\xbd", b"\xe4\xbd", b""),
        ] {
            let (passed, boundary) = cut_anywhere(bytes);
            assert_eq!(
                (boundary.open(), boundary.held()),
                (open, held),
                "{bytes:?}"
            );
            assert_eq!(passed, bytes[..bytes.len() - held.len()]);
        }
    }
}
