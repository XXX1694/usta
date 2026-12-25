use std::f32::consts::{LN_10, PI};

const RATE: u32 = 44_100;
const ATTACK: f32 = 0.008;
const RELEASE: f32 = 0.040;
const PARTIALS: [(f32, f32, f32); 3] = [(1.0, 1.0, 1.0), (2.0, 0.22, 0.55), (3.01, 0.07, 0.30)];
const LOUD: f32 = -25.0;
const LOUDEST: f32 = -12.0;
const HEAD: u32 = 44;
const PLAIN: u16 = 1;
const BYTES: u16 = 2;
const HIGHEST: f32 = 32_767.0;

pub(super) const D4: f32 = 293.66;
pub(super) const D5: f32 = 587.33;
pub(super) const FS5: f32 = 739.99;
pub(super) const A5: f32 = 880.00;
pub(super) const D6: f32 = 1_174.66;

pub(super) struct Note {
    pub at: f32,
    pub high: f32,
    pub loud: f32,
    pub fades: f32,
}

pub(super) struct Tune {
    pub long: f32,
    pub notes: &'static [Note],
}

fn samples(seconds: f32) -> usize {
    (seconds * RATE as f32).round() as usize
}

fn level(decibels: f32) -> f32 {
    (decibels / 20.0 * LN_10).exp()
}

impl Note {
    fn sounds(&self, passed: f32) -> f32 {
        let rise = 0.5 - 0.5 * (PI * (passed / ATTACK).min(1.0)).cos();
        let partials = PARTIALS.iter().map(|(ratio, loud, decay)| {
            let fade = (-passed / (self.fades * decay)).exp();
            loud * fade * (2.0 * PI * self.high * ratio * passed).sin()
        });
        self.loud * rise * partials.sum::<f32>()
    }
}

impl Tune {
    pub(super) fn played(&self) -> Vec<f32> {
        let mut heard = vec![0.0_f32; samples(self.long)];
        for note in self.notes {
            let sounding = heard.iter_mut().skip(samples(note.at)).enumerate();
            for (index, value) in sounding {
                *value += note.sounds(index as f32 / RATE as f32);
            }
        }
        let tail = samples(RELEASE);
        let from = heard.len().saturating_sub(tail);
        for (index, value) in heard.iter_mut().skip(from).enumerate() {
            *value *= 0.5 + 0.5 * (PI * (index + 1) as f32 / tail as f32).cos();
        }
        let gain = gain_of(&heard);
        heard.iter_mut().for_each(|value| *value *= gain);
        heard
    }

    pub(super) fn wav(&self) -> Vec<u8> {
        let heard = self.played();
        let size = u32::try_from(heard.len()).unwrap_or_default() * u32::from(BYTES);
        let mut file = Vec::with_capacity(size as usize + HEAD as usize);
        file.extend(b"RIFF");
        file.extend((size + HEAD - 8).to_le_bytes());
        file.extend(b"WAVEfmt ");
        file.extend(16_u32.to_le_bytes());
        file.extend(PLAIN.to_le_bytes());
        file.extend(1_u16.to_le_bytes());
        file.extend(RATE.to_le_bytes());
        file.extend((RATE * u32::from(BYTES)).to_le_bytes());
        file.extend(BYTES.to_le_bytes());
        file.extend((BYTES * 8).to_le_bytes());
        file.extend(b"data");
        file.extend(size.to_le_bytes());
        for value in heard {
            let value = (value * HIGHEST).round().clamp(-HIGHEST, HIGHEST);
            file.extend((value as i16).to_le_bytes());
        }
        file
    }
}

fn mean(heard: &[f32]) -> f32 {
    let sum: f32 = heard.iter().map(|value| value * value).sum();
    (sum / heard.len().max(1) as f32).sqrt()
}

fn peak(heard: &[f32]) -> f32 {
    heard.iter().fold(0.0, |peak, value| value.abs().max(peak))
}

fn gain_of(heard: &[f32]) -> f32 {
    let (mean, peak) = (mean(heard), peak(heard));
    if mean == 0.0 {
        return 1.0;
    }
    (level(LOUD) / mean).min(level(LOUDEST) / peak)
}

#[cfg(test)]
mod tests {
    use super::super::Sound;
    use super::*;

    fn decibels(value: f32) -> f32 {
        20.0 * value.log10()
    }

    fn strength(heard: &[f32], high: f32) -> f32 {
        let turn = |index: usize| 2.0 * PI * high * index as f32 / RATE as f32;
        let along = |of: fn(f32) -> f32| -> f32 {
            let parts = heard.iter().enumerate();
            parts.map(|(index, value)| value * of(turn(index))).sum()
        };
        along(f32::cos).hypot(along(f32::sin))
    }

    #[test]
    fn each_sound_is_as_loud_as_the_others_and_begins_and_ends_in_silence() {
        for sound in Sound::ALL {
            let heard = sound.tune().played();
            assert!((decibels(mean(&heard)) + 25.0).abs() < 0.1, "{sound:?}");
            assert!(decibels(peak(&heard)) <= -12.0, "{sound:?}");
            assert_eq!(heard[0], 0.0, "{sound:?}");
            assert!(heard[heard.len() - 1].abs() < 0.000_1, "{sound:?}");
            let drift: f32 = heard.iter().sum::<f32>() / heard.len() as f32;
            assert!(drift.abs() < 0.001, "{sound:?}");
            assert!((0.4..=0.6).contains(&sound.tune().long), "{sound:?}");
        }
    }

    #[test]
    fn a_sound_holds_its_notes_and_no_others() {
        for sound in Sound::ALL {
            let heard = sound.tune().played();
            let of = |high| strength(&heard, high);
            let least = sound.tune().notes.iter().map(|note| of(note.high));
            let least = least.fold(f32::MAX, f32::min);
            assert!(least > 10.0 * of(5_000.0), "{sound:?} hisses");
            assert!(least > 3.0 * of(130.0), "{sound:?} hums");
        }
    }

    #[test]
    fn a_file_says_how_long_it_is() {
        for sound in Sound::ALL {
            let file = sound.wav();
            let number = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
            assert_eq!((&file[..4], &file[8..16]), (&b"RIFF"[..], &b"WAVEfmt "[..]));
            assert_eq!(number(4) as usize, file.len() - 8);
            assert_eq!(number(40) as usize, file.len() - 44);
            assert_eq!(number(24), RATE);
        }
    }
}
