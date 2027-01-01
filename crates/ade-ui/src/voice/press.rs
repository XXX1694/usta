use std::sync::Arc;

use ade_core::week::Opened;
use ade_voice::{Door, Fail, FetchFail, Going, HearFail, Lang, SayFail, Told};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

use super::speech::Speech;
use super::spot::Spot;
use super::{Phase, Reason, Voice, written};
use crate::tokens::motion::{VOICE_LOOKS, VOICE_TELLS};
use crate::tokens::waits::{
    VOICE_ENDS_IN_SILENCE, VOICE_PRESS_REPEATS, VOICE_SAYS_WHY, VOICE_WAITS_FOR_THE_WINDOW,
};
use crate::week;

fn of_the_window() -> Lang {
    Lang::of_code(ade_words::tongue().code()).unwrap_or_default()
}

fn why_nothing_is_heard(fail: HearFail) -> Reason {
    match fail {
        HearFail::NoDevice => Reason::NoMicrophone,
        HearFail::NoPermission => Reason::NoPermission,
        HearFail::Unavailable => Reason::Unavailable,
    }
}

impl Voice {
    fn turns(&mut self, phase: Phase, window: &mut Window, cx: &mut Context<Self>) {
        self.phase = phase;
        if matches!(phase, Phase::Reason(_)) {
            self.wave = self.wave.wrapping_add(1);
            let wave = self.wave;
            self.tells = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(VOICE_SAYS_WHY).await;
                this.update_in(cx, |voice, window, cx| {
                    if voice.wave == wave && matches!(voice.phase, Phase::Reason(_)) {
                        voice.turns(Phase::Idle, window, cx);
                    }
                })
                .ok();
            }));
        }
        cx.notify();
        window.refresh();
    }

    fn says_why(&mut self, reason: Reason, window: &mut Window, cx: &mut Context<Self>) {
        self.lets_go();
        if let Some(next) = self.next.take() {
            self.spot = Some(next);
        }
        self.turns(Phase::Reason(reason), window, cx);
    }

    fn lets_go(&mut self) {
        (self.listening, self.written, self.fetches) = (None, None, None);
        (self.leaves, self.changed_at, self.away_since) = (None, None, None);
        self.is_known = false;
        self.heard.clear();
    }

    fn speech(&mut self, cx: &Context<Self>) -> Option<Arc<dyn Speech>> {
        if self.speech.is_none() {
            let cockpit = self.cockpit.upgrade();
            let home = cockpit.and_then(|cockpit| cockpit.read(cx).data_home());
            let home = home.or_else(|| {
                let kept = crate::storage::default_path()?;
                kept.parent().map(|folder| folder.to_path_buf())
            });
            self.speech = home.map(|home| Arc::new(Door::new(home)) as Arc<dyn Speech>);
        }
        self.speech.clone()
    }

    pub(super) fn pressed(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let before = self.pressed_at.replace(now);
        let is_here = self.is_at(spot.place());
        let is_a_repeat = before.is_some_and(|at| now - at < VOICE_PRESS_REPEATS);
        if is_here && is_a_repeat {
            return;
        }
        match self.phase {
            Phase::Idle | Phase::Reason(_) => self.begins(spot, window, cx),
            Phase::Downloading if is_here => self.cancels(window, cx),
            Phase::Downloading => {
                self.spot = Some(spot);
                cx.notify();
                window.refresh();
            }
            Phase::Working if is_here => {}
            Phase::Opening | Phase::Listening | Phase::Working => {
                self.next = (!is_here).then_some(spot);
                self.ends(window, cx);
            }
        }
    }

    pub(super) fn ends(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match (&self.listening, self.phase) {
            (Some(listening), Phase::Listening) => {
                listening.stops();
                self.turns(Phase::Working, window, cx);
            }
            (_, Phase::Opening) => {
                self.wave = self.wave.wrapping_add(1);
                self.goes_on(window, cx);
            }
            _ => {}
        }
    }

    fn begins(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        spot.focuses(window, cx);
        self.spot = Some(spot);
        let pen = self
            .cockpit
            .upgrade()
            .and_then(|cockpit| cockpit.read(cx).pen());
        week::opened(Opened::Voice, pen, cx);
        let Some(speech) = self.speech(cx) else {
            return self.says_why(Reason::Unavailable, window, cx);
        };
        let first = *self.lang.get_or_insert_with(of_the_window);
        match speech.is_ready_for(first) {
            true => self.opens(speech, first, window, cx),
            false => self.downloads(speech, first, window, cx),
        }
    }

    fn goes_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.lets_go();
        self.turns(Phase::Idle, window, cx);
        if let Some(spot) = self.next.take() {
            self.begins(spot, window, cx);
        }
    }

    fn opens(
        &mut self,
        speech: Arc<dyn Speech>,
        first: Lang,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.lets_go();
        self.wave = self.wave.wrapping_add(1);
        let wave = self.wave;
        self.turns(Phase::Opening, window, cx);
        let open = cx.background_spawn(async move { speech.listens(first) });
        self.work = Some(cx.spawn_in(window, async move |this, cx| {
            let result = open.await;
            let is_open = this.update_in(cx, |voice, window, cx| {
                if voice.wave != wave {
                    return false;
                }
                match result {
                    Ok(listening) => {
                        voice.listening = Some(listening);
                        voice.changed_at = Some(cx.background_executor().now());
                        voice.leaves_with_the_window(window, cx);
                        voice.turns(Phase::Listening, window, cx);
                        true
                    }
                    Err(fail) => {
                        voice.says_why(why_nothing_is_heard(fail), window, cx);
                        false
                    }
                }
            });
            let mut goes_on = is_open.unwrap_or(false);
            while goes_on {
                cx.background_executor().timer(VOICE_LOOKS).await;
                let looked = this.update_in(cx, |voice, window, cx| {
                    voice.wave == wave && voice.looks(window, cx)
                });
                goes_on = looked.unwrap_or(false);
            }
        }));
    }

    fn leaves_with_the_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leaves = Some(cx.observe_window_activation(window, |voice, window, cx| {
            if !window.is_window_active() {
                voice.ends(window, cx);
            }
        }));
    }

    fn looks(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let (Some(listening), Some(spot)) = (&self.listening, self.spot.clone()) else {
            return false;
        };
        let told = listening.told();
        let is_news = told.text != self.heard;
        let stands = match is_news {
            true => written::puts(&mut self.written, &spot, &told.text, window, cx),
            false => written::stands_still(&mut self.written, &spot, cx),
        };
        if !stands {
            tracing::debug!("the person took the field over");
            self.goes_on(window, cx);
            return false;
        }
        self.keeps(&told, is_news, window, cx);
        match told.over {
            Some(over) => self.is_over(over, window, cx),
            None => {
                self.ends_in_silence(window, cx);
                self.ends_away(window, cx);
            }
        }
        told.over.is_none()
    }

    fn keeps(&mut self, told: &Told, is_news: bool, window: &mut Window, cx: &mut Context<Self>) {
        let turned = told.is_known && (!self.is_known || self.lang != Some(told.lang));
        if turned {
            (self.lang, self.is_known) = (Some(told.lang), true);
        }
        let is_fetching = told.fetches != self.fetches;
        self.fetches = told.fetches;
        if is_news {
            told.text.clone_into(&mut self.heard);
        }
        if is_news || told.fetches.is_some() {
            self.changed_at = Some(cx.background_executor().now());
        }
        if is_news || turned || is_fetching {
            cx.notify();
            window.refresh();
        }
    }

    fn ends_in_silence(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let since = self.changed_at.filter(|_| self.phase == Phase::Listening);
        if since.is_some_and(|since| now - since >= VOICE_ENDS_IN_SILENCE) {
            self.ends(window, cx);
        }
    }

    fn ends_away(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_window_active() || self.phase != Phase::Listening {
            self.away_since = None;
            return;
        }
        let now = cx.background_executor().now();
        if now - *self.away_since.get_or_insert(now) >= VOICE_WAITS_FOR_THE_WINDOW {
            self.ends(window, cx);
        }
    }

    fn is_over(&mut self, over: Result<(), Fail>, window: &mut Window, cx: &mut Context<Self>) {
        let reason = match over {
            Ok(()) if self.heard.is_empty() && self.next.is_none() => Reason::Nothing,
            Ok(()) => return self.goes_on(window, cx),
            Err(Fail::Hear(fail)) => why_nothing_is_heard(fail),
            Err(Fail::Say(SayFail::BadPack(pack))) => {
                if let Some(speech) = self.speech.clone() {
                    cx.background_spawn(async move { speech.forgets(pack) })
                        .detach();
                }
                Reason::Damaged
            }
            Err(Fail::Say(SayFail::NoPack)) => Reason::Unavailable,
            Err(Fail::Say(SayFail::Failed)) => Reason::Failed,
        };
        self.says_why(reason, window, cx);
    }

    fn downloads(
        &mut self,
        speech: Arc<dyn Speech>,
        first: Lang,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let going = Arc::new(Going::default());
        self.going = Some(Arc::clone(&going));
        self.turns(Phase::Downloading, window, cx);
        self.tells = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(VOICE_TELLS).await;
                let done = this.update_in(cx, |voice, window, cx| {
                    cx.notify();
                    window.refresh();
                    let going = voice.going.as_ref();
                    going.is_none_or(|going| going.percent() >= 100)
                });
                if done.unwrap_or(true) {
                    break;
                }
            }
        }));
        let of_the_pack = Arc::clone(&speech);
        let brought = cx.background_spawn(async move { of_the_pack.readies(first, &going) });
        self.work = Some(cx.spawn_in(window, async move |this, cx| {
            let result = brought.await;
            this.update_in(cx, |voice, window, cx| {
                (voice.tells, voice.going) = (None, None);
                match result {
                    Ok(()) if window.is_window_active() => voice.opens(speech, first, window, cx),
                    Ok(()) => voice.goes_on(window, cx),
                    Err(FetchFail::Cancelled) => voice.says_why(Reason::Cancelled, window, cx),
                    Err(FetchFail::Offline) => voice.says_why(Reason::NoNetwork, window, cx),
                    Err(FetchFail::Damaged) => voice.says_why(Reason::Damaged, window, cx),
                    Err(_) => voice.says_why(Reason::Failed, window, cx),
                }
            })
            .ok();
        }));
    }

    pub(super) fn cancels(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(listening) = self.listening.as_ref().filter(|_| self.fetches.is_some()) {
            listening.does_without();
        }
        if self.phase == Phase::Downloading {
            if let Some(going) = &self.going {
                going.cancel();
            }
            cx.notify();
            window.refresh();
        }
    }
}
