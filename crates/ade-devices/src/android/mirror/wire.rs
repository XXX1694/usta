use bytes::{Buf, Bytes, BytesMut};

use super::installed::Dialect;

const H264: u32 = 0x6832_3634;
const NO_STREAM: u32 = 0;
const NOT_SET_UP: u32 = 1;
const WORD: usize = 4;
const SIDES: usize = 8;
const HEADER: usize = 12;
const LARGEST: usize = 16 * 1024 * 1024;
const TOP_BIT: u32 = 63;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    Size(u32, u32),
    Settings(Bytes),
    Frame {
        is_whole: bool,
        micros: u64,
        bytes: Bytes,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum Garbled {
    #[error("the phone sends no video")]
    NoVideo,
    #[error("the phone could not set its encoder up")]
    NotSetUp,
    #[error("the video comes in another format: {0:#010x}")]
    Format(u32),
    #[error("a piece of {0} bytes")]
    Length(usize),
    #[error("a screen of {0} by {1}")]
    Size(u32, u32),
}

#[derive(Clone, Copy, Debug)]
enum Awaits {
    Format,
    Size,
    Pieces,
}

pub(super) struct Wire {
    dialect: Dialect,
    awaits: Awaits,
    kept: BytesMut,
}

impl Dialect {
    fn flag(self, place: u32) -> u64 {
        let first = match self {
            Dialect::SizeAtTheStart => TOP_BIT,
            Dialect::SizeOnTheWay => TOP_BIT - 1,
        };
        1 << (first - place)
    }

    fn settings(self) -> u64 {
        self.flag(0)
    }

    fn whole(self) -> u64 {
        self.flag(1)
    }
}

impl Wire {
    pub(super) fn speaking(dialect: Dialect) -> Self {
        Self {
            dialect,
            awaits: Awaits::Format,
            kept: BytesMut::new(),
        }
    }

    pub(super) fn heard(&mut self) -> &mut BytesMut {
        &mut self.kept
    }

    pub(super) fn next(&mut self) -> Result<Option<Told>, Garbled> {
        loop {
            match self.awaits {
                Awaits::Format => {
                    if self.kept.len() < WORD {
                        return Ok(None);
                    }
                    is_h264(self.kept.get_u32())?;
                    self.awaits = match self.dialect {
                        Dialect::SizeAtTheStart => Awaits::Size,
                        Dialect::SizeOnTheWay => Awaits::Pieces,
                    };
                }
                Awaits::Size => {
                    if self.kept.len() < SIDES {
                        return Ok(None);
                    }
                    self.awaits = Awaits::Pieces;
                    return self.size().map(Some);
                }
                Awaits::Pieces => return self.piece(),
            }
        }
    }

    fn size(&mut self) -> Result<Told, Garbled> {
        let (width, height) = (self.kept.get_u32(), self.kept.get_u32());
        if width == 0 || height == 0 {
            return Err(Garbled::Size(width, height));
        }
        Ok(Told::Size(width, height))
    }

    fn piece(&mut self) -> Result<Option<Told>, Garbled> {
        if self.kept.len() < HEADER {
            return Ok(None);
        }
        let mut header = &self.kept[..HEADER];
        let marks = header.get_u64();
        if self.dialect == Dialect::SizeOnTheWay && marks >> TOP_BIT == 1 {
            self.kept.advance(WORD);
            return self.size().map(Some);
        }
        let length = header.get_u32() as usize;
        if length == 0 || length > LARGEST {
            return Err(Garbled::Length(length));
        }
        if self.kept.len() < HEADER + length {
            self.kept.reserve(HEADER + length - self.kept.len());
            return Ok(None);
        }
        self.kept.advance(HEADER);
        let bytes = self.kept.split_to(length).freeze();
        if marks & self.dialect.settings() != 0 {
            return Ok(Some(Told::Settings(bytes)));
        }
        Ok(Some(Told::Frame {
            is_whole: marks & self.dialect.whole() != 0,
            micros: marks & (self.dialect.whole() - 1),
            bytes,
        }))
    }
}

fn is_h264(format: u32) -> Result<(), Garbled> {
    match format {
        H264 => Ok(()),
        NO_STREAM => Err(Garbled::NoVideo),
        NOT_SET_UP => Err(Garbled::NotSetUp),
        other => Err(Garbled::Format(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::stream::{Sent, spoken};
    use super::*;

    const DIALECTS: [Dialect; 2] = [Dialect::SizeAtTheStart, Dialect::SizeOnTheWay];

    fn all_of(dialect: Dialect, bytes: &[u8], at_once: usize) -> Result<Vec<Told>, Garbled> {
        let mut wire = Wire::speaking(dialect);
        let mut told = Vec::new();
        for part in bytes.chunks(at_once) {
            wire.heard().extend_from_slice(part);
            while let Some(piece) = wire.next()? {
                told.push(piece);
            }
        }
        Ok(told)
    }

    #[test]
    fn a_stream_is_read_the_same_however_it_is_cut() {
        for dialect in DIALECTS {
            let sent = [
                Sent::Size(1080, 2400),
                Sent::Settings(b"settings"),
                Sent::Whole(7, b"whole"),
                Sent::Change(16_667, b"change"),
            ];
            let bytes = spoken(dialect, &sent);
            let expected = [
                Told::Size(1080, 2400),
                Told::Settings(Bytes::from_static(b"settings")),
                Told::Frame {
                    is_whole: true,
                    micros: 7,
                    bytes: Bytes::from_static(b"whole"),
                },
                Told::Frame {
                    is_whole: false,
                    micros: 16_667,
                    bytes: Bytes::from_static(b"change"),
                },
            ];
            for at_once in [1, 5, 13, bytes.len()] {
                let told = all_of(dialect, &bytes, at_once);
                assert_eq!(
                    told.as_deref(),
                    Ok(&expected[..]),
                    "{dialect:?} by {at_once}"
                );
            }
        }
    }

    #[test]
    fn a_turned_phone_tells_its_new_size_on_the_way() {
        let sent = [
            Sent::Size(1080, 2400),
            Sent::Whole(1, b"a"),
            Sent::Size(2400, 1080),
            Sent::Whole(2, b"b"),
        ];
        let dialect = Dialect::SizeOnTheWay;
        let told = all_of(dialect, &spoken(dialect, &sent), 64).unwrap_or_default();
        assert_eq!(told.len(), 4);
        assert_eq!(told[2], Told::Size(2400, 1080));
    }

    #[test]
    fn what_is_no_h264_stream_is_refused() {
        let dialect = Dialect::SizeOnTheWay;
        let refused = |bytes: &[u8]| all_of(dialect, bytes, bytes.len()).err();
        assert_eq!(refused(&[0, 0, 0, 0]), Some(Garbled::NoVideo));
        assert_eq!(refused(&[0, 0, 0, 1]), Some(Garbled::NotSetUp));
        assert_eq!(refused(b"h265"), Some(Garbled::Format(0x6832_3635)));
        let empty = spoken(dialect, &[Sent::Size(4, 4), Sent::Whole(1, b"")]);
        assert_eq!(refused(&empty), Some(Garbled::Length(0)));
        assert_eq!(
            refused(&spoken(dialect, &[Sent::Size(0, 4)])),
            Some(Garbled::Size(0, 4))
        );
        let mut endless = spoken(dialect, &[]);
        endless.extend([0; 8]);
        endless.extend(u32::MAX.to_be_bytes());
        assert_eq!(refused(&endless), Some(Garbled::Length(u32::MAX as usize)));
    }
}
