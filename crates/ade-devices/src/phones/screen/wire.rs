use std::io::{self, Read, Write};

use super::shot::{Shot, is_a_screen};
use crate::live::{Memory, Pace};

const HEAD: usize = 20;
const LONGEST: usize = 4096;
const NO_REASON: &str = "no reason given";

const SHOT: u32 = 1;
const ASKS: u32 = 2;
const REFUSED: u32 = 3;
const SEEKS: u32 = 4;
const UNSEEN: u32 = 5;
const DARK: u32 = 6;
const NOTE: u32 = 7;
const BROKEN: u32 = 8;

const PACES: [(u8, Asked); 4] = [
    (b'f', Asked::Pace(Pace::Full)),
    (b'l', Asked::Pace(Pace::Low)),
    (b'p', Asked::Pace(Pace::Paused)),
    (b'a', Asked::Again),
];

#[derive(Debug)]
pub(super) enum Told {
    Shot(Shot),
    Asks,
    Refused,
    Seeks,
    Unseen,
    Dark,
    Note(String),
    Broken(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Pace(Pace),
    Again,
}

fn strange(what: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

fn shortened(text: &str) -> &str {
    if text.is_empty() {
        return NO_REASON;
    }
    let mut end = text.len().min(LONGEST);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

impl Told {
    pub(super) fn write(&self, out: &mut impl Write) -> io::Result<()> {
        let (kind, bytes) = match self {
            Told::Shot(shot) => return written(shot, out),
            Told::Asks => (ASKS, ""),
            Told::Refused => (REFUSED, ""),
            Told::Seeks => (SEEKS, ""),
            Told::Unseen => (UNSEEN, ""),
            Told::Dark => (DARK, ""),
            Told::Note(text) => (NOTE, shortened(text)),
            Told::Broken(why) => (BROKEN, shortened(why)),
        };
        out.write_all(&head([kind, 0, 0, 0, size(bytes.len())]))?;
        out.write_all(bytes.as_bytes())?;
        out.flush()
    }

    pub(super) fn read(from: &mut impl Read) -> io::Result<Self> {
        let mut head = [0; HEAD];
        from.read_exact(&mut head)?;
        let mut words = [0; HEAD / 4];
        for (word, bytes) in words.iter_mut().zip(head.as_chunks::<4>().0) {
            *word = u32::from_le_bytes(*bytes);
        }
        let [kind, width, height, stride, length] = words;
        Ok(match kind {
            SHOT => {
                let stride = stride as usize;
                if !is_a_screen((width, height), stride)
                    || length as usize != stride * height as usize
                {
                    return Err(strange(format!(
                        "a picture of {width} by {height} in {length} bytes"
                    )));
                }
                let mut memory = Memory::blank(length as usize)?;
                from.read_exact(memory.bytes_mut())?;
                Told::Shot(Shot::holding(memory, (width, height), stride))
            }
            ASKS => Told::Asks,
            REFUSED => Told::Refused,
            SEEKS => Told::Seeks,
            UNSEEN => Told::Unseen,
            DARK => Told::Dark,
            NOTE => Told::Note(text(from, length)?),
            BROKEN => Told::Broken(text(from, length)?),
            other => return Err(strange(format!("no message has the number {other}"))),
        })
    }
}

fn size(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

fn head(words: [u32; HEAD / 4]) -> [u8; HEAD] {
    let mut bytes = [0; HEAD];
    for (slot, word) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(words) {
        *slot = word.to_le_bytes();
    }
    bytes
}

fn written(shot: &Shot, out: &mut impl Write) -> io::Result<()> {
    let bytes = shot.bytes();
    let (width, height) = shot.size();
    out.write_all(&head([
        SHOT,
        width,
        height,
        size(shot.stride()),
        size(bytes.len()),
    ]))?;
    out.write_all(bytes)?;
    out.flush()
}

fn text(from: &mut impl Read, length: u32) -> io::Result<String> {
    let length = length as usize;
    if length > LONGEST {
        return Err(strange(format!("a text of {length} bytes")));
    }
    let mut bytes = vec![0; length];
    from.read_exact(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

impl Asked {
    pub(super) fn write(self, out: &mut impl Write) -> io::Result<()> {
        let known = PACES.iter().find(|(_, asked)| *asked == self);
        let letter = known.map_or(b'p', |(letter, _)| *letter);
        out.write_all(&[letter])?;
        out.flush()
    }

    pub(super) fn read(from: &mut impl Read) -> io::Result<Option<Self>> {
        let mut letter = [0];
        from.read_exact(&mut letter)?;
        let known = PACES.iter().find(|(known, _)| *known == letter[0]);
        Ok(known.map(|(_, asked)| *asked))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn returned(told: &Told) -> io::Result<Told> {
        let mut bytes = Vec::new();
        told.write(&mut bytes)?;
        Told::read(&mut bytes.as_slice())
    }

    #[test]
    fn a_picture_arrives_as_it_was() -> io::Result<()> {
        let bgra: Vec<u8> = (0..24).collect();
        let shot = Shot::of_bgra(&bgra, 12, (3, 2))?;
        let Told::Shot(arrived) = returned(&Told::Shot(shot.share()))? else {
            panic!("it is no picture any more");
        };
        assert!(arrived.is_like(&shot));
        assert_eq!(arrived.size(), (3, 2));
        Ok(())
    }

    #[test]
    fn every_other_word_arrives_as_it_was() -> io::Result<()> {
        assert!(matches!(returned(&Told::Asks)?, Told::Asks));
        assert!(matches!(returned(&Told::Refused)?, Told::Refused));
        assert!(matches!(returned(&Told::Seeks)?, Told::Seeks));
        assert!(matches!(returned(&Told::Unseen)?, Told::Unseen));
        assert!(matches!(returned(&Told::Dark)?, Told::Dark));
        let why = "ж".repeat(LONGEST);
        let Told::Broken(short) = returned(&Told::Broken(why.clone()))? else {
            panic!("the reason is lost");
        };
        assert!(why.starts_with(&short) && !short.is_empty());
        for (_, asked) in PACES {
            let mut bytes = Vec::new();
            asked.write(&mut bytes)?;
            assert_eq!(Asked::read(&mut bytes.as_slice())?, Some(asked));
        }
        assert_eq!(Asked::read(&mut [0].as_slice())?, None);
        Ok(())
    }

    #[test]
    fn a_picture_that_lies_about_its_size_is_refused() {
        for words in [
            [SHOT, 0, 10, 40, 400],
            [SHOT, 10, 10, 40, 399],
            [SHOT, 10, 10, 39, 390],
            [SHOT, u32::MAX, 1, u32::MAX, u32::MAX],
            [NOTE, 0, 0, 0, u32::MAX],
            [99, 0, 0, 0, 0],
        ] {
            assert!(
                Told::read(&mut head(words).as_slice()).is_err(),
                "{words:?}"
            );
        }
    }
}
