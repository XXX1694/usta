use std::f64::consts::PI;

const CROSSINGS: f64 = 16.0;
const PASSES: f64 = 0.92;

pub struct Rate {
    up: usize,
    down: usize,
    half: usize,
    weights: Vec<Vec<f32>>,
    kept: Vec<f32>,
    at: usize,
    phase: usize,
}

fn common(one: usize, other: usize) -> usize {
    match other {
        0 => one,
        _ => common(other, one % other),
    }
}

fn weight(from_the_middle: f64, passes: f64, half: f64) -> f64 {
    if from_the_middle.abs() >= half {
        return 0.0;
    }
    let turns = PI * passes * from_the_middle;
    let wave = match turns.abs() < 1e-9 {
        true => 1.0,
        false => turns.sin() / turns,
    };
    wave * (0.5 + 0.5 * (PI * from_the_middle / half).cos())
}

fn weights_of(phase: f64, passes: f64, half: usize) -> Vec<f32> {
    let places = 0..2 * half;
    let before = half as f64 - 1.0 + phase;
    let all: Vec<f64> = places
        .map(|at| weight(at as f64 - before, passes, half as f64))
        .collect();
    let whole: f64 = all.iter().sum();
    all.into_iter().map(|one| (one / whole) as f32).collect()
}

impl Rate {
    pub fn new(from: u32, to: u32) -> Self {
        let (from, to) = (from.max(1) as usize, to.max(1) as usize);
        let shared = common(from, to);
        let (up, down) = (to / shared, from / shared);
        let passes = PASSES * (up as f64 / down as f64).min(1.0);
        let half = (CROSSINGS / passes).ceil() as usize;
        let phases = (0..up).map(|phase| phase as f64 / up as f64);
        Self {
            up,
            down,
            half,
            weights: phases.map(|it| weights_of(it, passes, half)).collect(),
            kept: vec![0.0; half - 1],
            at: 0,
            phase: 0,
        }
    }

    pub fn takes(&mut self, sound: &[f32]) -> Vec<f32> {
        if self.up == self.down {
            return sound.to_vec();
        }
        self.kept.extend_from_slice(sound);
        let mut out = Vec::with_capacity(sound.len() * self.up / self.down + 1);
        while self.at + 2 * self.half <= self.kept.len() {
            let here = &self.kept[self.at..self.at + 2 * self.half];
            let weights = &self.weights[self.phase];
            out.push(here.iter().zip(weights).map(|(one, by)| one * by).sum());
            self.phase += self.down;
            self.at += self.phase / self.up;
            self.phase %= self.up;
        }
        let gone = self.at.min(self.kept.len());
        self.kept.drain(..gone);
        self.at -= gone;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(turns: f64, rate: u32) -> Vec<f32> {
        let all = 0..rate as usize / 2;
        all.map(|at| (2.0 * PI * turns * at as f64 / f64::from(rate)).sin() as f32)
            .collect()
    }

    fn loudest(sound: &[f32]) -> f32 {
        let middle = &sound[sound.len() / 4..sound.len() * 3 / 4];
        middle.iter().fold(0.0, |most, one| most.max(one.abs()))
    }

    #[test]
    fn a_voice_passes_and_what_is_too_high_does_not_fold_back_into_it() {
        for from in [44_100, 48_000, 96_000] {
            let voice = Rate::new(from, 16_000).takes(&tone(1_000.0, from));
            assert!((voice.len() as i64 - 8_000).abs() < 20, "{}", voice.len());
            assert!((loudest(&voice) - 1.0).abs() < 0.02);
            let hiss = Rate::new(from, 16_000).takes(&tone(12_000.0, from));
            assert!(loudest(&hiss) < 0.01, "{}", loudest(&hiss));
        }
    }

    #[test]
    fn a_sound_in_pieces_is_the_same_sound() {
        for from in [8_000, 44_100, 48_000] {
            let sound = tone(700.0, from);
            let whole = Rate::new(from, 16_000).takes(&sound);
            let mut rate = Rate::new(from, 16_000);
            let pieces = sound.chunks(313).flat_map(|piece| rate.takes(piece));
            assert_eq!(pieces.collect::<Vec<_>>(), whole);
        }
    }

    #[test]
    fn a_microphone_that_already_speaks_the_rate_is_left_alone() {
        let sound = tone(700.0, 16_000);
        assert_eq!(Rate::new(16_000, 16_000).takes(&sound), sound);
    }
}
