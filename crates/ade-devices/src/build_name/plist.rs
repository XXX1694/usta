use std::str::from_utf8;

const BINARY: &[u8] = b"bplist00";
const KEY: &str = "CFBundleIdentifier";
const TRAILER: usize = 32;
const A_NUMBER: u8 = 0x1;
const ASCII: u8 = 0x5;
const A_DICTIONARY: u8 = 0xd;
const LONGER: usize = 0xf;

struct Plist<'a> {
    whole: &'a [u8],
    of_an_offset: usize,
    of_a_name: usize,
    offsets: usize,
}

fn number(whole: &[u8], at: usize, size: usize) -> Option<usize> {
    let bytes = whole.get(at..at.checked_add(size)?)?;
    let folded = bytes.iter().try_fold(0_usize, |sum, byte| {
        Some(sum.checked_mul(256)? | usize::from(*byte))
    });
    folded.filter(|_| size > 0)
}

impl<'a> Plist<'a> {
    fn place(&self, object: usize) -> Option<usize> {
        let at = self
            .offsets
            .checked_add(object.checked_mul(self.of_an_offset)?)?;
        number(self.whole, at, self.of_an_offset)
    }

    fn head(&self, at: usize) -> Option<(u8, usize, usize)> {
        let marker = *self.whole.get(at)?;
        let (kind, count) = (marker >> 4, usize::from(marker & 0xf));
        if count != LONGER {
            return Some((kind, count, at + 1));
        }
        let of_the_count = *self.whole.get(at + 1)?;
        let size = 1_usize.checked_shl(u32::from(of_the_count & 0xf))?;
        let count = number(self.whole, at + 2, size)?;
        (of_the_count >> 4 == A_NUMBER).then_some((kind, count, at + 2 + size))
    }

    fn text(&self, object: usize) -> Option<&'a str> {
        let (kind, length, at) = self.head(self.place(object)?)?;
        let bytes = self.whole.get(at..at.checked_add(length)?)?;
        (kind == ASCII).then(|| from_utf8(bytes).ok())?
    }

    fn value_of(&self, dictionary: usize, sought: &str) -> Option<&'a str> {
        let (kind, count, at) = self.head(self.place(dictionary)?)?;
        if kind != A_DICTIONARY || count > self.whole.len() {
            return None;
        }
        let name = |index: usize| number(self.whole, at + index * self.of_a_name, self.of_a_name);
        let is_it = |index: &usize| name(*index).and_then(|key| self.text(key)) == Some(sought);
        let found = (0..count).find(is_it)?;
        self.text(name(count + found)?)
    }
}

fn in_binary(whole: &[u8]) -> Option<String> {
    let trailer = whole.len().checked_sub(TRAILER)?;
    let plist = Plist {
        whole,
        of_an_offset: usize::from(whole[trailer + 6]),
        of_a_name: usize::from(whole[trailer + 7]),
        offsets: number(whole, trailer + 24, 8)?,
    };
    let top = number(whole, trailer + 16, 8)?;
    plist.value_of(top, KEY).map(str::to_owned)
}

fn in_words(whole: &[u8]) -> Option<String> {
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..roxmltree::ParsingOptions::default()
    };
    let document = roxmltree::Document::parse_with_options(from_utf8(whole).ok()?, options).ok()?;
    let mut parts = document.root_element().first_element_child()?.children();
    let key = parts.find(|part| part.has_tag_name("key") && part.text() == Some(KEY))?;
    let value = key.next_sibling_element()?;
    value.text().map(|name| name.trim().to_owned())
}

pub(super) fn bundle_in(plist: &[u8]) -> Option<String> {
    match plist.starts_with(BINARY) {
        true => in_binary(plist),
        false => in_words(plist),
    }
}
