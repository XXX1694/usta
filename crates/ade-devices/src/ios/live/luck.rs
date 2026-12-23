use std::collections::VecDeque;
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(60);
const PAUSES: [Duration; 3] = [
    Duration::from_millis(100),
    Duration::from_millis(500),
    Duration::from_secs(2),
];

#[derive(Debug, Default)]
pub(super) struct Luck {
    falls: VecDeque<Instant>,
}

impl Luck {
    pub(super) fn fell(&mut self, now: Instant) -> Option<Duration> {
        while self
            .falls
            .front()
            .is_some_and(|fall| now.duration_since(*fall) > WINDOW)
        {
            self.falls.pop_front();
        }
        self.falls.push_back(now);
        PAUSES.get(self.falls.len() - 1).copied()
    }

    pub(super) fn falls(&self) -> usize {
        self.falls.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_falls_are_forgiven_within_a_minute_and_the_fourth_is_not() {
        let start = Instant::now();
        let mut luck = Luck::default();
        let pauses: Vec<_> = (0..4)
            .map(|second| luck.fell(start + Duration::from_secs(second)))
            .collect();
        assert_eq!(pauses[..3], PAUSES.map(Some));
        assert_eq!(pauses[3], None);
        assert_eq!(luck.falls(), 4);
    }

    #[test]
    fn old_falls_are_forgotten() {
        let start = Instant::now();
        let mut luck = Luck::default();
        for minute in 0..10 {
            let now = start + Duration::from_secs(minute * 61);
            assert_eq!(luck.fell(now), Some(PAUSES[0]));
        }
    }
}
