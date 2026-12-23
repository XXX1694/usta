use std::time::Duration;

use gpui_kit::{Pixels, px};

pub const TRAVEL: Duration = Duration::from_millis(600);
pub const OPENS: Duration = Duration::from_millis(430);
pub const STANDS: Duration = Duration::from_millis(500);
pub const WORDS_WAIT: Duration = Duration::from_millis(90);
pub const WORDS_COME: Duration = Duration::from_millis(170);
const SPRING: f32 = 20.9;
pub const LIGHTS: Duration = Duration::from_millis(500);
pub const PRUNED: Duration = Duration::from_millis(1_200);
pub const STILL_STEP: Duration = Duration::from_millis(900);

pub const SIGN: Pixels = px(10.);
pub const SLOT: Pixels = px(16.);
pub const LANE: f32 = 20.;
pub const TIME: Pixels = px(36.);
pub const CORNER: f32 = 7.;
pub const DOT: f32 = 3.;

pub const MOST_ROOMY: usize = 8;
pub const OPEN: f32 = 44.;
pub const FOLDED: f32 = 34.;
pub const TIGHT: f32 = 28.;
pub const BAR: f32 = 6.;
pub const BAR_TIGHT: f32 = 4.;
pub const UNDER_BAR: f32 = 10.;
pub const UNDER_BAR_FOLDED: f32 = 5.;
pub const UNDER_BAR_TIGHT: f32 = 3.;
pub const SAID: f32 = 4.;
pub const SAID_LIT: f32 = 8.;
pub const REACH: Pixels = px(14.);
pub const WAITS_SHARE: f32 = 0.33;
pub const WAITED_SHARE: f32 = 0.5;
pub const SHIMMERS: f32 = 0.55;
pub const FROM_SHARE: f32 = 0.6;

pub const WORD: Pixels = px(44.);
pub const NEWEST: Pixels = px(28.);
pub const LAST: f32 = 60.;
pub const TALK_LEAST: f32 = 180.;
pub const PLAYHEAD: Pixels = px(18.);
pub const STEPS_BACK: f32 = 0.35;

pub const ASKED_LINES: usize = 8;
pub const URGENT_LINES: usize = 4;
pub const TASK_LINES: usize = 6;
pub const FOUND_LINES: usize = 3;
pub const RESULT_LINES: usize = 6;

pub fn opened(passed: Duration) -> f32 {
    if passed >= OPENS {
        return 1.0;
    }
    let turned = SPRING * passed.as_secs_f32();
    1.0 - (1.0 + turned) * (-turned).exp()
}

pub fn words_shown(passed: Duration) -> f32 {
    let since = passed.saturating_sub(WORDS_WAIT);
    (since.as_secs_f32() / WORDS_COME.as_secs_f32()).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_opens_is_quick_at_first_lands_softly_and_never_overshoots() {
        let at = |millis| opened(Duration::from_millis(millis));
        assert_eq!(at(0), 0.0);
        assert!(at(80) > 0.45 && at(80) < 0.55, "half way after 80 ms");
        assert!(at(190) > 0.88);
        assert_eq!(at(430), 1.0);
        let all: Vec<f32> = (0..=430).map(at).collect();
        assert!(all.is_sorted() && all.iter().all(|share| *share <= 1.0));
        assert_eq!(words_shown(Duration::from_millis(90)), 0.0);
        assert_eq!(words_shown(Duration::from_millis(260)), 1.0);
    }
}
