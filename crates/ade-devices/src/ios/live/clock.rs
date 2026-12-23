use std::time::{Duration, Instant};

unsafe extern "C" {
    fn clock_gettime_nsec_np(clock: libc::clockid_t) -> u64;
}

pub(super) fn nanos() -> u64 {
    unsafe { clock_gettime_nsec_np(libc::CLOCK_UPTIME_RAW) }
}

pub(super) fn instant_of(taken: u64) -> Instant {
    let now = Instant::now();
    let age = Duration::from_nanos(nanos().saturating_sub(taken));
    now.checked_sub(age).unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_of_another_process_becomes_a_moment_of_this_one() {
        let earlier = nanos().saturating_sub(40_000_000);
        let age = instant_of(earlier).elapsed();
        assert!(age >= Duration::from_millis(40) && age < Duration::from_secs(2));
        assert!(instant_of(u64::MAX).elapsed() < Duration::from_secs(1));
    }
}
