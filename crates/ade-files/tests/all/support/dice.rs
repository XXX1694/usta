use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

const SEED: &str = "USTA_TEST_SEED";

pub struct Dice(u64);

impl Dice {
    pub fn thrown(test: &str) -> Self {
        let told = env::var(SEED).ok().and_then(|seed| seed.parse().ok());
        let seed = told.unwrap_or_else(|| {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            u64::from(now.subsec_nanos())
        });
        println!("{test}: {SEED}={seed}");
        Self::of(seed)
    }

    pub fn of(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % most as u64).unwrap()
    }
}
