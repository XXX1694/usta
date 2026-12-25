use std::time::{Duration, Instant, SystemTime};

use crate::forwarder::ASK_SECONDS;

const BEFORE_THE_HOOK: Duration = Duration::from_secs(30);

pub(crate) fn usual() -> Duration {
    Duration::from_secs(u64::from(ASK_SECONDS)).saturating_sub(BEFORE_THE_HOOK)
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Patience {
    limit: Duration,
    awake: Instant,
    wall: SystemTime,
}

impl Patience {
    pub(crate) fn starting(limit: Duration) -> Self {
        Self {
            limit,
            awake: Instant::now(),
            wall: SystemTime::now(),
        }
    }

    pub(crate) fn left(&self) -> Duration {
        self.left_at(Instant::now(), SystemTime::now())
    }

    pub(crate) fn has_run_out(&self) -> bool {
        self.left().is_zero()
    }

    fn left_at(&self, awake: Instant, wall: SystemTime) -> Duration {
        let awake = awake.saturating_duration_since(self.awake);
        let wall = wall.duration_since(self.wall).unwrap_or_default();
        self.limit.saturating_sub(awake.max(wall))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    #[test]
    fn a_mac_that_slept_has_waited_all_the_same() {
        let patience = Patience::starting(usual());
        let (awake, wall) = (patience.awake, patience.wall);
        assert_eq!(
            patience.left_at(awake + MINUTE, wall + MINUTE),
            usual() - MINUTE
        );
        assert_eq!(
            patience.left_at(awake + MINUTE, wall + usual() + MINUTE),
            Duration::ZERO
        );
    }

    #[test]
    fn a_clock_set_back_does_not_make_it_wait_longer() {
        let patience = Patience::starting(usual());
        let (awake, wall) = (patience.awake, patience.wall);
        assert_eq!(
            patience.left_at(awake + MINUTE, wall - MINUTE * 60),
            usual() - MINUTE
        );
    }

    #[test]
    fn usta_gives_up_before_the_hook_does() {
        assert!(usual() < Duration::from_secs(u64::from(ASK_SECONDS)));
    }
}
