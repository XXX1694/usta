use std::sync::Arc;
use std::sync::Mutex;

use ade_ui::voice::{self, Speech};
use ade_voice::{FetchFail, Going, HearFail, Hearing, Pack, SayFail};
use gpui_kit::{
    App, ElementId, KeyDownEvent, KeyUpEvent, Keystroke, PlatformInput, VisualTestContext, Window,
};

use super::wakeups::pass;

const KEY: &str = "f4";
const A_SECOND: usize = 16_000;

pub struct Ears {
    pub says: Mutex<String>,
    pub lacks: Mutex<Option<HearFail>>,
    pub asked: Mutex<Vec<String>>,
}

impl Speech for Ears {
    fn has(&self, _: Pack) -> bool {
        true
    }

    fn ensure(&self, _: Pack, going: &Going) -> Result<(), FetchFail> {
        going.done();
        Ok(())
    }

    fn hear(&self) -> Result<Hearing, HearFail> {
        match self.lacks.lock().unwrap().take() {
            Some(fail) => Err(fail),
            None => Ok(Hearing::from_pcm(vec![0.0; A_SECOND])),
        }
    }

    fn recognize(&self, _: Pack, lang: &str, pcm: &[f32]) -> Result<String, SayFail> {
        assert_eq!(pcm.len(), A_SECOND, "all that was said comes");
        self.asked.lock().unwrap().push(lang.to_owned());
        Ok(self.says.lock().unwrap().clone())
    }

    fn forget(&self, _: Pack) {}
}

impl Ears {
    pub fn on(cx: &mut VisualTestContext) -> Arc<Self> {
        let ears = Arc::new(Self {
            says: Mutex::default(),
            lacks: Mutex::default(),
            asked: Mutex::default(),
        });
        let hears = Arc::clone(&ears) as Arc<dyn Speech>;
        cx.update(|_, cx| voice::hears_with(hears, cx));
        ears
    }

    pub fn hear(&self, words: &str, cx: &mut VisualTestContext) {
        self.says.lock().unwrap().replace_range(.., words);
        holds(cx);
        lets_go(cx);
    }
}

pub fn holds(cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse(KEY).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke,
        is_held: false,
        prefer_character_input: false,
    });
    cx.run_until_parked();
    pass(2, cx);
}

pub fn lets_go(cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse(KEY).unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
    pass(3, cx);
}

pub fn part(place: impl Into<ElementId>, part: &'static str) -> ElementId {
    ade_ui::ids::voice_part(&place.into(), part)
}

pub fn holds_now(window: &mut Window, cx: &mut App) {
    let pressed = KeyDownEvent {
        keystroke: Keystroke::parse(KEY).unwrap(),
        is_held: false,
        prefer_character_input: false,
    };
    window.dispatch_event(PlatformInput::KeyDown(pressed), cx);
}

pub fn lets_go_now(window: &mut Window, cx: &mut App) {
    let keystroke = Keystroke::parse(KEY).unwrap();
    window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
}
