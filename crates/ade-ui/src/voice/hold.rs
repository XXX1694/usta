use std::sync::Arc;

use ade_voice::{Door, FetchFail, Going, HearFail, Hearing, Pack, SayFail};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

use super::speech::Speech;
use super::spot::Spot;
use super::{Phase, Reason, Voice};
use crate::tokens::motion::VOICE_TELLS;
use crate::tokens::waits::VOICE_SAYS_WHY;

fn pack() -> Pack {
    ade_voice::pack_for(ade_words::tongue().code())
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
        if let Some(next) = self.next.take() {
            self.spot = Some(next);
        }
        self.turns(Phase::Reason(reason), window, cx);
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

    pub(super) fn down(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        self.held = true;
        self.leaves = Some(cx.observe_window_activation(window, |voice, window, cx| {
            if !window.is_window_active() {
                voice.up(window, cx);
            }
        }));
        match self.phase {
            Phase::Listening => return,
            Phase::Working => {
                self.next = Some(spot);
                return;
            }
            Phase::Downloading if self.going.as_ref().is_none_or(|it| !it.is_cancelled()) => {
                self.spot = Some(spot);
                cx.notify();
                return window.refresh();
            }
            Phase::Opening => self.wave = self.wave.wrapping_add(1),
            Phase::Downloading | Phase::Idle | Phase::Reason(_) => {}
        }
        self.spot = Some(spot);
        let Some(speech) = self.speech(cx) else {
            return self.says_why(Reason::Unavailable, window, cx);
        };
        match speech.has(pack()) {
            true => self.opens(speech, window, cx),
            false => self.downloads(speech, window, cx),
        }
    }

    fn goes_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.turns(Phase::Idle, window, cx);
        let spot = self.next.take().or_else(|| self.spot.clone());
        if let Some(spot) = spot.filter(|_| self.held) {
            self.down(spot, window, cx);
        }
    }

    fn opens(&mut self, speech: Arc<dyn Speech>, window: &mut Window, cx: &mut Context<Self>) {
        self.wave = self.wave.wrapping_add(1);
        let wave = self.wave;
        self.turns(Phase::Opening, window, cx);
        let open = cx.background_spawn(async move { speech.hear() });
        self.work = Some(cx.spawn_in(window, async move |this, cx| {
            let result = open.await;
            this.update_in(cx, |voice, window, cx| {
                if voice.wave != wave {
                    if let Ok(hearing) = result {
                        lets_go_of(hearing, cx);
                    }
                    return;
                }
                voice.work = None;
                match result {
                    Ok(hearing) if voice.held => {
                        voice.hearing = Some(hearing);
                        voice.turns(Phase::Listening, window, cx);
                    }
                    Ok(hearing) => voice.recognizes(hearing, window, cx),
                    Err(fail) => voice.says_why(why_nothing_is_heard(fail), window, cx),
                }
            })
            .ok();
        }));
    }

    pub(super) fn up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.held = false;
        self.next = None;
        self.leaves = None;
        if self.phase != Phase::Listening {
            return;
        }
        match self.hearing.take() {
            Some(hearing) => self.recognizes(hearing, window, cx),
            None => self.turns(Phase::Idle, window, cx),
        }
    }

    fn recognizes(&mut self, hearing: Hearing, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(speech), Some(spot)) = (self.speech.clone(), self.spot.clone()) else {
            lets_go_of(hearing, cx);
            return self.says_why(Reason::Unavailable, window, cx);
        };
        let lang = ade_voice::lang_for(ade_words::tongue().code());
        let pack = pack();
        self.turns(Phase::Working, window, cx);
        let ears = Arc::clone(&speech);
        let heard = cx.background_spawn(async move {
            let pcm = hearing.take()?;
            Ok::<_, HearFail>(ears.recognize(pack, lang, &pcm))
        });
        self.work = Some(cx.spawn_in(window, async move |this, cx| {
            let heard = heard.await;
            this.update_in(cx, |voice, window, cx| {
                voice.work = None;
                match heard {
                    Err(fail) => voice.says_why(why_nothing_is_heard(fail), window, cx),
                    Ok(Err(SayFail::NoPack)) => voice.says_why(Reason::Unavailable, window, cx),
                    Ok(Err(SayFail::BadPack)) => {
                        cx.background_spawn(async move { speech.forget(pack) })
                            .detach();
                        voice.says_why(Reason::Damaged, window, cx);
                    }
                    Ok(Err(_)) => voice.says_why(Reason::Failed, window, cx),
                    Ok(Ok(words)) => {
                        window.defer(cx, move |window, cx| spot.takes(&words, window, cx));
                        voice.goes_on(window, cx);
                    }
                }
            })
            .ok();
        }));
    }

    fn downloads(&mut self, speech: Arc<dyn Speech>, window: &mut Window, cx: &mut Context<Self>) {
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
        let brought = cx.background_spawn(async move { speech.ensure(pack(), &going) });
        self.work = Some(cx.spawn_in(window, async move |this, cx| {
            let result = brought.await;
            this.update_in(cx, |voice, window, cx| {
                (voice.tells, voice.going, voice.work) = (None, None, None);
                match result {
                    Ok(()) => voice.goes_on(window, cx),
                    Err(FetchFail::Cancelled) if voice.held => voice.goes_on(window, cx),
                    Err(FetchFail::Cancelled) => voice.says_why(Reason::Cancelled, window, cx),
                    Err(FetchFail::Offline) => voice.says_why(Reason::NoNetwork, window, cx),
                    Err(FetchFail::Damaged) => voice.says_why(Reason::Damaged, window, cx),
                    Err(_) => voice.says_why(Reason::Failed, window, cx),
                }
            })
            .ok();
        }));
    }

    pub(super) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(going) = &self.going {
            going.cancel();
        }
        self.held = false;
        if self.phase == Phase::Downloading {
            self.says_why(Reason::Cancelled, window, cx);
        }
    }
}

fn lets_go_of(hearing: Hearing, cx: &Context<Voice>) {
    cx.background_spawn(async move { drop(hearing) }).detach();
}
