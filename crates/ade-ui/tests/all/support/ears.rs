use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_ui::voice::{self, Listens, Speech};
use ade_voice::{Fail, FetchFail, Going, HearFail, Lang, Pack, Told};
use gpui_kit::{App, ElementId, KeyDownEvent, Keystroke, PlatformInput, VisualTestContext, Window};

use super::wakeups::pass;

const KEY: &str = "f4";
const A_LOOK: Duration = Duration::from_millis(100);
const NOT_A_REPEAT: Duration = Duration::from_millis(700);

#[derive(Default)]
pub struct Ears {
    pub says: Arc<Mutex<String>>,
    pub speaks: Arc<Mutex<Option<Lang>>>,
    pub fetches: Arc<Mutex<Option<(Lang, u8)>>>,
    pub fails: Arc<Mutex<Option<Fail>>>,
    pub lacks: Mutex<Option<HearFail>>,
    pub asked: Mutex<Vec<Lang>>,
    pub is_new_here: AtomicBool,
}

struct Heard {
    first: Lang,
    says: Arc<Mutex<String>>,
    speaks: Arc<Mutex<Option<Lang>>>,
    fetches: Arc<Mutex<Option<(Lang, u8)>>>,
    fails: Arc<Mutex<Option<Fail>>>,
    is_stopped: AtomicBool,
}

impl Listens for Heard {
    fn told(&self) -> Told {
        let speaks = *self.speaks.lock().unwrap();
        let fetches = *self.fetches.lock().unwrap();
        let fail = self.fails.lock().unwrap().map(Err);
        let is_over = self.is_stopped.load(Ordering::Relaxed) && fetches.is_none();
        Told {
            text: self.says.lock().unwrap().clone(),
            lang: speaks.unwrap_or(self.first),
            is_known: speaks.is_some(),
            fetches,
            over: fail.or(is_over.then_some(Ok(()))),
        }
    }

    fn stops(&self) {
        self.is_stopped.store(true, Ordering::Relaxed);
    }

    fn does_without(&self) {
        *self.fetches.lock().unwrap() = None;
    }
}

impl Speech for Ears {
    fn is_ready_for(&self, _: Lang) -> bool {
        !self.is_new_here.load(Ordering::Relaxed)
    }

    fn readies(&self, _: Lang, going: &Going) -> Result<(), FetchFail> {
        if going.is_cancelled() {
            return Err(FetchFail::Cancelled);
        }
        going.done();
        Ok(())
    }

    fn listens(&self, first: Lang) -> Result<Box<dyn Listens>, HearFail> {
        if let Some(fail) = self.lacks.lock().unwrap().take() {
            return Err(fail);
        }
        self.asked.lock().unwrap().push(first);
        Ok(Box::new(Heard {
            first,
            says: Arc::clone(&self.says),
            speaks: Arc::clone(&self.speaks),
            fetches: Arc::clone(&self.fetches),
            fails: Arc::clone(&self.fails),
            is_stopped: AtomicBool::new(false),
        }))
    }

    fn forgets(&self, _: Pack) {}
}

impl Ears {
    pub fn on(cx: &mut VisualTestContext) -> Arc<Self> {
        let ears = Arc::new(Self::default());
        let hears = Arc::clone(&ears) as Arc<dyn Speech>;
        cx.update(|window, cx| {
            window.activate_window();
            voice::hears_with(hears, cx);
        });
        ears
    }

    pub fn say(&self, words: &str, cx: &mut VisualTestContext) {
        self.says.lock().unwrap().replace_range(.., words);
        looks(cx);
    }

    pub fn hear(&self, words: &str, cx: &mut VisualTestContext) {
        self.says.lock().unwrap().replace_range(.., words);
        begins(cx);
        ends(cx);
    }
}

pub fn looks(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.executor().advance_clock(A_LOOK);
    cx.run_until_parked();
    pass(3, cx);
}

pub fn begins(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(NOT_A_REPEAT);
    cx.update(presses_now);
    looks(cx);
}

pub fn ends(cx: &mut VisualTestContext) {
    begins(cx);
}

pub fn part(place: impl Into<ElementId>, part: &'static str) -> ElementId {
    ade_ui::ids::voice_part(&place.into(), part)
}

pub fn presses_now(window: &mut Window, cx: &mut App) {
    keeps_pressing_now(false, window, cx);
}

pub fn keeps_pressing_now(is_held: bool, window: &mut Window, cx: &mut App) {
    let pressed = KeyDownEvent {
        keystroke: Keystroke::parse(KEY).unwrap(),
        is_held,
        prefer_character_input: false,
    };
    window.dispatch_event(PlatformInput::KeyDown(pressed), cx);
}
