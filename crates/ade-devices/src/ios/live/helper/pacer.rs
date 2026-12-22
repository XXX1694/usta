use std::time::{Duration, Instant};

use crate::live::Pace;

const NOW_AND_THEN: Duration = Duration::from_millis(200);

#[derive(Debug, Default)]
pub(super) struct Pacer {
    pace: Pace,
    told: Option<Instant>,
    owed: bool,
}

impl Pacer {
    pub(super) fn pace(&mut self, pace: Pace) {
        self.pace = pace;
        self.owed = false;
    }

    pub(super) fn framed(&mut self, now: Instant) -> bool {
        match self.pace {
            Pace::Full => self.tells(now),
            Pace::Paused => false,
            Pace::Low if self.next_at().is_none_or(|at| at <= now) => self.tells(now),
            Pace::Low => {
                self.owed = true;
                false
            }
        }
    }

    pub(super) fn due(&self) -> Option<Instant> {
        self.next_at().filter(|_| self.owed)
    }

    pub(super) fn is_due(&mut self, now: Instant) -> bool {
        self.due().is_some_and(|at| at <= now) && self.tells(now)
    }

    fn next_at(&self) -> Option<Instant> {
        self.told.map(|told| told + NOW_AND_THEN)
    }

    fn tells(&mut self, now: Instant) -> bool {
        self.told = Some(now);
        self.owed = false;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_low_pace_skips_pictures_but_never_the_last_one() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut pacer = Pacer::default();
        assert!(!pacer.framed(at(0)));
        pacer.pace(Pace::Low);
        assert!(pacer.framed(at(0)));
        let told = (1..60).filter(|step| pacer.framed(at(step * 16))).count();
        assert_eq!(told, 4);
        assert!(!pacer.framed(at(960)));
        let due = pacer.due();
        assert!(due.is_some_and(|due| due > at(960) && due <= at(1160)));
        assert!(!pacer.is_due(at(961)));
        assert!(pacer.is_due(at(1200)));
        assert_eq!(pacer.due(), None);
        assert!(!pacer.is_due(at(2000)));
    }

    #[test]
    fn a_full_pace_tells_everything() {
        let now = Instant::now();
        let mut pacer = Pacer::default();
        pacer.pace(Pace::Full);
        assert!((0..50).all(|_| pacer.framed(now)));
        assert_eq!(pacer.due(), None);
    }
}
