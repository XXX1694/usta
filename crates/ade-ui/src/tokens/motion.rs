use std::time::Duration;

pub const FAST: Duration = Duration::from_millis(120);
pub const BASE: Duration = Duration::from_millis(160);
pub const REST: Duration = Duration::from_millis(300);
pub const REPEAT: Duration = Duration::from_secs(2);
pub const DRAFT_IS_SEEN: Duration = Duration::from_millis(700);
pub const SERIES: Duration = Duration::from_secs(1);
pub const DEVELOP: Duration = Duration::from_millis(420);
pub const TURN: Duration = Duration::from_millis(240);
pub const STAGGER: Duration = Duration::from_millis(70);
pub const WORDS: Duration = Duration::from_millis(420);
pub const WORD_STEP: Duration = Duration::from_millis(28);
pub const STEP: Duration = Duration::from_millis(40);
pub const MARK: Duration = Duration::from_millis(2_400);
pub const PRIDE: Duration = Duration::from_millis(1_400);
pub const LIGHT: Duration = Duration::from_millis(1_800);
pub const LIGHT_SHARE: f32 = 1.4 / 1.8;
pub const DOTS: Duration = Duration::from_millis(1_200);
pub const WAVE: Duration = Duration::from_millis(1_200);
pub const FALL: Duration = Duration::from_millis(1_200);
pub const FALL_SEEN: Duration = Duration::from_millis(120);
pub const FALL_ROOM: Duration = Duration::from_millis(770);
pub const FOLDS_AFTER: Duration = Duration::from_millis(60);
pub const FEATHER_GROWS: Duration = Duration::from_millis(360);
pub const LINE_FADES: Duration = Duration::from_millis(450);
pub const LINE_GONE: Duration = Duration::from_millis(570);
pub const FOLDED: Duration = Duration::from_millis(790);
pub const UNFOLDED: Duration = Duration::from_millis(600);
pub const VERB: Duration = Duration::from_millis(3_200);
pub const FOUND: Duration = Duration::from_millis(1_200);
pub const FRESH: Duration = Duration::from_millis(600);
pub const SECOND: Duration = Duration::from_secs(1);
pub const LONG_LOOK: Duration = Duration::from_secs(4);
pub const LONG_STEP: Duration = Duration::from_secs(5);
pub const AGES: Duration = Duration::from_secs(20);

pub const RESPONSE: Duration = Duration::from_millis(300);
pub const OPENS: Duration = Duration::from_millis(430);
pub const LEAVES: Duration = Duration::from_millis(360);
pub const STANDS: Duration = Duration::from_millis(500);
pub const WORDS_WAIT: Duration = Duration::from_millis(90);
pub const SAID_WAIT: Duration = Duration::from_millis(205);
pub const WORDS_COME: Duration = Duration::from_millis(170);
pub const WORDS_GO: Duration = Duration::from_millis(60);
pub const ENDING_GOES: Duration = Duration::from_millis(80);
pub const ENDING_BARE: Duration = Duration::from_millis(50);
pub const ENDING_COMES: Duration = Duration::from_millis(120);
pub const ANSWER_STANDS: Duration = Duration::from_millis(1_600);
pub const DONE_STANDS: Duration = Duration::from_millis(600);
pub const DIGIT_TURNS: Duration = Duration::from_millis(200);
pub const DIGIT_STEP: Duration = Duration::from_millis(30);
pub const NOW_GOES: Duration = Duration::from_millis(90);
pub const NOW_COMES: Duration = Duration::from_millis(200);
pub const NOW_STOOD: Duration = Duration::from_millis(400);
pub const SIGN_COMES_FROM: f32 = 0.6;
pub const SIGN_RUNS: Duration = Duration::from_millis(1_600);
pub const SPRING: f32 = 20.9;
pub const SPRING_LEAVES: f32 = 24.9;

pub fn lit(at: f32) -> f32 {
    (at / LIGHT_SHARE).min(1.0)
}

pub const PROOF_WAIT: Duration = Duration::from_secs(3);
pub const VOICE_TELLS: Duration = Duration::from_millis(100);
pub const VOICE_LOOKS: Duration = Duration::from_millis(80);
