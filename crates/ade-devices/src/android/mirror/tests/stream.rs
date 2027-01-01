use super::super::installed::Dialect;

pub(in crate::android::mirror) const TWO_COLOURS: &[u8] =
    include_bytes!("../../../../tests/fixtures/mirror/two_colours.h264");

const START: [u8; 4] = [0, 0, 0, 1];
const KIND: u8 = 0x1f;
const SEQUENCE: u8 = 7;
const PICTURE: u8 = 8;

#[derive(Clone, Copy, Debug)]
pub(in crate::android::mirror) enum Sent<'a> {
    Size(u32, u32),
    Settings(&'a [u8]),
    Whole(u64, &'a [u8]),
    Change(u64, &'a [u8]),
}

pub(in crate::android::mirror) fn spoken(dialect: Dialect, sent: &[Sent<'_>]) -> Vec<u8> {
    let mut bytes = b"h264".to_vec();
    for piece in sent {
        bytes.extend(written(dialect, *piece));
    }
    bytes
}

pub(in crate::android::mirror) fn written(dialect: Dialect, sent: Sent<'_>) -> Vec<u8> {
    let (settings, whole) = match dialect {
        Dialect::SizeAtTheStart => (1 << 63, 1 << 62),
        Dialect::SizeOnTheWay => (1 << 62, 1 << 61),
    };
    let piece = |marks: u64, bytes: &[u8]| {
        let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
        [&marks.to_be_bytes()[..], &length.to_be_bytes(), bytes].concat()
    };
    match sent {
        Sent::Size(width, height) => {
            let mut size = match dialect {
                Dialect::SizeAtTheStart => Vec::new(),
                Dialect::SizeOnTheWay => vec![0x80, 0, 0, 0],
            };
            size.extend(width.to_be_bytes());
            size.extend(height.to_be_bytes());
            size
        }
        Sent::Settings(bytes) => piece(settings, bytes),
        Sent::Whole(micros, bytes) => piece(whole | micros, bytes),
        Sent::Change(micros, bytes) => piece(micros, bytes),
    }
}

pub(in crate::android::mirror) fn recorded(video: &[u8]) -> (Vec<u8>, Vec<Vec<u8>>) {
    let mut starts: Vec<usize> = (0..video.len())
        .filter(|at| video[*at..].starts_with(&START[1..]))
        .map(|at| at - usize::from(at > 0 && video[at - 1] == 0))
        .collect();
    starts.push(video.len());
    let mut settings = Vec::new();
    let mut pictures = Vec::new();
    for pair in starts.windows(2) {
        let unit = &video[pair[0]..pair[1]];
        let first = unit.iter().position(|byte| *byte == 1);
        let kind = first.map_or(0, |start| unit[start + 1] & KIND);
        match kind {
            SEQUENCE | PICTURE => settings.extend_from_slice(unit),
            _ => pictures.push(unit.to_vec()),
        }
    }
    (settings, pictures)
}
