use std::time::{Duration, Instant};

use gpui_kit::{App, Window};

use super::now;
use crate::tokens::motion::{
    LEAVES, OPENS, SPRING, SPRING_LEAVES, WORDS_COME, WORDS_GO, WORDS_WAIT,
};

const HALVINGS: u32 = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub opened: f32,
    pub words: f32,
}

fn sprung(passed: Duration, stiffness: f32, rests: Duration) -> f32 {
    if passed >= rests {
        return 1.0;
    }
    let reached = |passed: Duration| {
        let turned = stiffness * passed.as_secs_f32();
        1.0 - (1.0 + turned) * (-turned).exp()
    };
    reached(passed) / reached(rests)
}

pub fn opened(passed: Duration) -> f32 {
    sprung(passed, SPRING, OPENS)
}

pub fn left(passed: Duration) -> f32 {
    sprung(passed, SPRING_LEAVES, LEAVES)
}

pub fn words_shown(passed: Duration) -> f32 {
    let since = passed.saturating_sub(WORDS_WAIT);
    (since.as_secs_f32() / WORDS_COME.as_secs_f32()).min(1.0)
}

fn reached(share: f32, curve: impl Fn(Duration) -> f32, rests: Duration) -> Duration {
    let (mut early, mut late) = (Duration::ZERO, rests);
    for _ in 0..HALVINGS {
        let middle = (early + late) / 2;
        if curve(middle) < share {
            early = middle;
        } else {
            late = middle;
        }
    }
    early
}

impl Edge {
    pub const WHOLE: Self = Self {
        opened: 1.0,
        words: 1.0,
    };
    pub const NOTHING: Self = Self {
        opened: 0.0,
        words: 0.0,
    };

    pub fn opening(passed: Duration) -> Self {
        Self {
            opened: opened(passed),
            words: words_shown(passed),
        }
    }

    pub fn leaving(passed: Duration) -> Self {
        let gone = passed.as_secs_f32() / WORDS_GO.as_secs_f32();
        Self {
            opened: 1.0 - left(passed),
            words: (1.0 - gone).max(0.0),
        }
    }

    pub fn at(open: bool, since: Option<Instant>, now: Instant) -> Self {
        let passed = since.map(|since| now.saturating_duration_since(since));
        match (open, passed) {
            (true, Some(passed)) => Self::opening(passed),
            (false, Some(passed)) => Self::leaving(passed),
            (true, None) => Self::WHOLE,
            (false, None) => Self::NOTHING,
        }
    }

    pub fn shown(open: bool, since: Option<Instant>, window: &Window, cx: &App) -> Self {
        let since = since.filter(|_| !cx.reduce_motion());
        let now = now(cx);
        if since.is_some_and(|since| is_on_its_way(open, since, now)) {
            window.request_animation_frame();
        }
        Self::at(open, since, now)
    }

    pub fn moves(self) -> bool {
        self != Self::WHOLE && self != Self::NOTHING
    }
}

fn is_on_its_way(open: bool, since: Instant, now: Instant) -> bool {
    let rests = if open { OPENS } else { LEAVES };
    now.saturating_duration_since(since) < rests
}

pub fn turned_at(open: bool, since: Option<Instant>, now: Instant) -> Instant {
    let share = Edge::at(!open, since, now).opened;
    let ahead = match open {
        true => reached(share, opened, OPENS),
        false => reached(1.0 - share, left, LEAVES),
    };
    now.checked_sub(ahead).unwrap_or(now)
}

pub fn closing_since(share: f32, now: Instant) -> Instant {
    let ahead = reached(1.0 - share, opened, OPENS);
    now.checked_sub(ahead).unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn millis(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn what_opens_is_quick_at_first_lands_softly_and_never_overshoots() {
        let at = |after| opened(millis(after));
        assert_eq!(at(0), 0.0);
        assert!(at(80) > 0.45 && at(80) < 0.55, "half way after 80 ms");
        assert!(at(190) > 0.88);
        assert_eq!(at(430), 1.0);
        let all: Vec<f32> = (0..=430).map(at).collect();
        assert!(all.is_sorted() && all.iter().all(|share| *share <= 1.0));
        assert!(1.0 - at(429) < 0.000_1, "the last step is not seen");
        assert_eq!(words_shown(millis(90)), 0.0);
        assert_eq!(words_shown(millis(260)), 1.0);
    }

    #[test]
    fn leaving_is_quicker_than_coming_and_its_words_go_first() {
        for after in [60, 120, 200, 300] {
            let gone = 1.0 - Edge::leaving(millis(after)).opened;
            assert!(gone > opened(millis(after)), "{after} ms");
        }
        assert_eq!(Edge::leaving(WORDS_GO).words, 0.0);
        assert_eq!(Edge::leaving(LEAVES), Edge::NOTHING);
    }

    #[test]
    fn a_movement_is_on_its_way_from_its_very_first_moment() {
        let start = Instant::now();
        for (open, rests) in [(true, OPENS), (false, LEAVES)] {
            assert!(is_on_its_way(open, start, start));
            assert!(is_on_its_way(open, start, start + rests - millis(1)));
            assert!(!is_on_its_way(open, start, start + rests));
        }
    }

    #[test]
    fn what_turns_back_half_way_goes_on_from_where_it_is() {
        let start = Instant::now();
        for (open, after) in [(false, 90), (true, 90), (false, 20), (true, 200)] {
            let now = start + millis(after);
            let before = Edge::at(!open, Some(start), now).opened;
            let since = turned_at(open, Some(start), now);
            let after = Edge::at(open, Some(since), now).opened;
            assert!((before - after).abs() < 0.01, "{before} and {after}");
        }
        let long_ago = start + millis(5_000);
        assert_eq!(turned_at(true, Some(start), long_ago), long_ago);
        assert_eq!(turned_at(false, None, long_ago), long_ago);
    }
}
