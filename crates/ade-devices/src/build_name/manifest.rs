use super::{long, short};

const WORDS: usize = 0x0001;
const ELEMENT: usize = 0x0102;
const IN_UTF8: usize = 1 << 8;
const BEFORE_THE_CHUNKS: usize = 8;
const OF_AN_ELEMENT: usize = 16;
const NOTHING: usize = 0xffff_ffff;
const ROOT: &str = "manifest";
const PACKAGE: &str = "package";

struct Words<'a> {
    chunk: &'a [u8],
}

impl Words<'_> {
    fn word(&self, index: usize) -> Option<String> {
        let chunk = self.chunk;
        if index >= long(chunk, 8)? {
            return None;
        }
        let offset = long(chunk, short(chunk, 2)? + index * 4)?;
        let at = long(chunk, 20)? + offset;
        match long(chunk, 16)? & IN_UTF8 {
            0 => {
                let (length, begins) = match short(chunk, at)? {
                    length if length < 0x8000 => (length, at + 2),
                    high => (((high & 0x7fff) << 16) | short(chunk, at + 2)?, at + 4),
                };
                let bytes = chunk.get(begins..begins + length * 2)?;
                let (units, _) = bytes.as_chunks::<2>();
                let units = units.iter().map(|unit| u16::from_le_bytes(*unit));
                String::from_utf16(&units.collect::<Vec<_>>()).ok()
            }
            _ => {
                let (_, at) = length_in_utf8(chunk, at)?;
                let (length, at) = length_in_utf8(chunk, at)?;
                String::from_utf8(chunk.get(at..at + length)?.to_vec()).ok()
            }
        }
    }
}

fn length_in_utf8(chunk: &[u8], at: usize) -> Option<(usize, usize)> {
    let first = usize::from(*chunk.get(at)?);
    if first < 0x80 {
        return Some((first, at + 1));
    }
    let second = usize::from(*chunk.get(at + 1)?);
    Some((((first & 0x7f) << 8) | second, at + 2))
}

fn package_of(element: &[u8], words: &Words<'_>) -> Option<String> {
    let named = long(element, OF_AN_ELEMENT + 4)?;
    if words.word(named)? != ROOT {
        return None;
    }
    let begins = OF_AN_ELEMENT + short(element, OF_AN_ELEMENT + 8)?;
    let (size, count) = (
        short(element, OF_AN_ELEMENT + 10)?,
        short(element, OF_AN_ELEMENT + 12)?,
    );
    (0..count).find_map(|index| {
        let at = begins + index * size;
        let is_plain = long(element, at)? == NOTHING;
        let is_it = is_plain && words.word(long(element, at + 4)?)? == PACKAGE;
        is_it.then(|| words.word(long(element, at + 8)?))?
    })
}

pub(super) fn package_in(manifest: &[u8]) -> Option<String> {
    let mut at = BEFORE_THE_CHUNKS;
    let mut words = None;
    loop {
        let (kind, size) = (short(manifest, at)?, long(manifest, at + 4)?);
        let chunk = manifest.get(at..at + size.max(BEFORE_THE_CHUNKS))?;
        match kind {
            WORDS => words = Some(Words { chunk }),
            ELEMENT => return package_of(chunk, words.as_ref()?),
            _ => {}
        }
        at += chunk.len();
    }
}
