const START: [u8; 3] = [0, 0, 1];
const KIND: u8 = 0x1f;
const SEQUENCE: u8 = 7;
const PICTURE: u8 = 8;
const DELIMITER: u8 = 9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Settings {
    pub(super) sequence: Vec<u8>,
    pub(super) picture: Vec<u8>,
}

fn units(bytes: &[u8]) -> Vec<&[u8]> {
    let starts: Vec<usize> = bytes
        .windows(START.len())
        .enumerate()
        .filter(|(_, window)| *window == START)
        .map(|(at, _)| at)
        .collect();
    let ends = starts.iter().skip(1).copied().chain([bytes.len()]);
    starts
        .iter()
        .zip(ends)
        .map(|(start, end)| without_padding(&bytes[start + START.len()..end]))
        .filter(|unit| !unit.is_empty())
        .collect()
}

fn without_padding(unit: &[u8]) -> &[u8] {
    let padding = unit.iter().rev().take_while(|byte| **byte == 0).count();
    &unit[..unit.len() - padding]
}

fn kind(unit: &[u8]) -> u8 {
    unit.first().map_or(0, |first| first & KIND)
}

impl Settings {
    pub(super) fn among(bytes: &[u8]) -> Option<Self> {
        let units = units(bytes);
        let first = |wanted: u8| units.iter().find(|unit| kind(unit) == wanted);
        Some(Self {
            sequence: first(SEQUENCE)?.to_vec(),
            picture: first(PICTURE)?.to_vec(),
        })
    }
}

pub(super) fn with_lengths(bytes: &[u8]) -> Vec<u8> {
    let mut packed = Vec::with_capacity(bytes.len() + START.len());
    let is_a_picture = |unit: &&[u8]| !matches!(kind(unit), SEQUENCE | PICTURE | DELIMITER);
    for unit in units(bytes).into_iter().filter(is_a_picture) {
        packed.extend((unit.len() as u32).to_be_bytes());
        packed.extend_from_slice(unit);
    }
    packed
}

#[cfg(test)]
mod tests {
    use super::super::tests::stream::{TWO_COLOURS, recorded};
    use super::*;

    #[test]
    fn units_are_found_behind_both_kinds_of_a_start() {
        let bytes = [
            0, 0, 0, 1, 0x67, 1, 2, 0, 0, 0, 1, 0x68, 3, 0, 0, 1, 0x65, 0, 0, 3, 1, 9,
        ];
        assert_eq!(
            Settings::among(&bytes),
            Some(Settings {
                sequence: vec![0x67, 1, 2],
                picture: vec![0x68, 3]
            })
        );
        assert_eq!(
            with_lengths(&bytes),
            [0, 0, 0, 6, 0x65, 0, 0, 3, 1, 9],
            "the settings go another way"
        );
        assert_eq!(Settings::among(&[0, 0, 1, 0x67, 1]), None);
        assert!(with_lengths(b"no start").is_empty());
    }

    #[test]
    fn a_recorded_video_gives_its_settings_and_whole_pictures() {
        let (settings, pictures) = recorded(TWO_COLOURS);
        let found = Settings::among(&settings).map(|found| (found.sequence[0], found.picture[0]));
        assert_eq!(
            found.map(|(one, other)| (one & KIND, other & KIND)),
            Some((7, 8))
        );
        assert!(pictures.len() > 2);
        for picture in pictures {
            let packed = with_lengths(&picture);
            let length = u32::from_be_bytes([packed[0], packed[1], packed[2], packed[3]]);
            assert_eq!(packed.len(), length as usize + 4);
        }
    }
}
