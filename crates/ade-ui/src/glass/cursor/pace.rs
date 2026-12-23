use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Next {
    Frame,
    At(Instant),
    Never,
}

impl Next {
    pub(super) fn sooner(self, other: Self) -> Self {
        match (self, other) {
            (Next::Frame, _) | (_, Next::Frame) => Next::Frame,
            (Next::At(one), Next::At(two)) => Next::At(one.min(two)),
            (Next::Never, other) | (other, Next::Never) => other,
        }
    }

    pub(super) fn change(self, now: Instant, at: Instant, moves: bool) -> Self {
        if at <= now {
            return self;
        }
        self.sooner(if moves { Next::Frame } else { Next::At(at) })
    }
}

pub(super) fn share(now: Instant, begins: Instant, lasts: Duration) -> f32 {
    let passed = now.saturating_duration_since(begins).as_secs_f32();
    (passed / lasts.as_secs_f32()).clamp(0., 1.)
}
