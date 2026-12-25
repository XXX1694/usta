use std::borrow::Cow;

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{UTF_16BE, UTF_16LE};

use crate::ends;

pub(crate) const MARK: &[u8] = b"\xEF\xBB\xBF";
const DOUBLED: &str = "\r\r\n";
const MARK_16_LITTLE: &[u8] = b"\xFF\xFE";
const MARK_16_BIG: &[u8] = b"\xFE\xFF";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Other(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ends {
    Lf,
    Crlf,
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    pub encoding: Encoding,
    pub bom: bool,
    pub ends: Ends,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            encoding: Encoding::Utf8,
            bom: false,
            ends: Ends::Lf,
        }
    }
}

impl Form {
    pub(crate) fn read(bytes: &[u8]) -> (String, Self) {
        let (text, encoding, bom) = decoded(bytes);
        let ends = ends::told(&text);
        let form = Self {
            encoding,
            bom,
            ends,
        };
        (ends::plain(&text).into_owned(), form)
    }

    pub(crate) fn written(&self, text: &str, before: &[u8]) -> Result<Vec<u8>, &'static str> {
        if let Encoding::Other(name) = self.encoding {
            return Err(name);
        }
        let before = String::from_utf8_lossy(before.strip_prefix(MARK).unwrap_or(before));
        let text = match before.contains(DOUBLED) {
            true => Cow::Borrowed(text),
            false => ends::plain(text),
        };
        let body = match self.ends {
            Ends::Lf => text.into_owned(),
            Ends::Crlf => ends::windows(&text),
            Ends::Mixed => ends::as_before(&text, &before),
        };
        let mark = if self.bom { MARK } else { &[] };
        Ok([mark, body.as_bytes()].concat())
    }
}

pub(crate) fn is_wide(bytes: &[u8]) -> bool {
    let little = bytes.starts_with(MARK_16_LITTLE) && !bytes.starts_with(b"\xFF\xFE\0\0");
    little || bytes.starts_with(MARK_16_BIG)
}

fn decoded(bytes: &[u8]) -> (String, Encoding, bool) {
    if is_wide(bytes) {
        let little = bytes.starts_with(MARK_16_LITTLE);
        let encoding = if little { UTF_16LE } else { UTF_16BE };
        let (text, _) = encoding.decode_without_bom_handling(&bytes[2..]);
        return (text.into_owned(), Encoding::Other(encoding.name()), true);
    }
    let body = bytes.strip_prefix(MARK);
    if let Ok(text) = str::from_utf8(body.unwrap_or(bytes)) {
        return (text.to_owned(), Encoding::Utf8, body.is_some());
    }
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
    detector.feed(bytes, true);
    let encoding = detector.guess(None, Utf8Detection::Deny);
    let (text, _) = encoding.decode_without_bom_handling(bytes);
    (text.into_owned(), Encoding::Other(encoding.name()), false)
}
