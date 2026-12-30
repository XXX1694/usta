use std::sync::Arc;

use ade_core::SessionId;
use ade_voice::{Door, FetchFail, Going, HearFail, Hearing, Pack, SayFail};
use gpui_kit::{App, AppContext as _, Context, Window};

use super::super::SessionView;
use super::{Phase, Reason};
use crate::tokens::motion::VOICE_TELLS;

impl SessionView {
    pub(super) fn voice_down(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.voice.held = true;
        let downloading = matches!(self.voice.phase, Phase::Downloading)
            && self
                .voice
                .going
                .as_ref()
                .is_none_or(|going| !going.is_cancelled());
        if downloading || matches!(self.voice.phase, Phase::Listening | Phase::Working) {
            return;
        }
        if matches!(self.voice.phase, Phase::Opening) {
            self.voice.wave = self.voice.wave.wrapping_add(1);
        }
        let Some(session) = self.shown else {
            self.voice.phase = Phase::Reason(Reason::Unavailable);
            cx.notify();
            return;
        };
        let Some(door) = self.voice_door(cx).cloned() else {
            self.voice.phase = Phase::Reason(Reason::Unavailable);
            cx.notify();
            return;
        };
        let pack = voice_pack();
        self.voice.for_session = Some(session);
        if !door.has(pack) {
            self.voice_download(door, pack, window, cx);
            return;
        }
        self.voice_open(door, window, cx);
    }

    fn voice_open(&mut self, door: Door, window: &mut Window, cx: &mut Context<Self>) {
        self.voice.wave = self.voice.wave.wrapping_add(1);
        let wave = self.voice.wave;
        self.voice.phase = Phase::Opening;
        cx.notify();
        let open = cx.background_spawn(async move { door.hear() });
        self.voice.work = Some(cx.spawn_in(window, async move |this, cx| {
            let result = open.await;
            this.update_in(cx, |view, window, cx| {
                if view.voice.wave != wave {
                    if let Ok(hearing) = result {
                        cx.background_spawn(async move {
                            drop(hearing);
                        })
                        .detach();
                    }
                    return;
                }
                view.voice.work = None;
                match result {
                    Ok(hearing) if view.voice.held => {
                        view.voice.hearing = Some(hearing);
                        view.voice.phase = Phase::Listening;
                        cx.notify();
                    }
                    Ok(hearing) => view.voice_recognize(hearing, window, cx),
                    Err(HearFail::NoDevice) => {
                        view.voice.phase = Phase::Reason(Reason::NoMicrophone);
                        cx.notify();
                    }
                    Err(HearFail::NoPermission) => {
                        view.voice.phase = Phase::Reason(Reason::NoPermission);
                        cx.notify();
                    }
                    Err(HearFail::Unavailable) => {
                        view.voice.phase = Phase::Reason(Reason::Unavailable);
                        cx.notify();
                    }
                }
            })
            .ok();
        }));
    }

    pub(super) fn voice_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.voice.held = false;
        if matches!(self.voice.phase, Phase::Opening) {
            return;
        }
        if !matches!(self.voice.phase, Phase::Listening) {
            return;
        }
        let Some(hearing) = self.voice.hearing.take() else {
            self.voice.phase = Phase::Idle;
            cx.notify();
            return;
        };
        self.voice_recognize(hearing, window, cx);
    }

    fn voice_recognize(&mut self, hearing: Hearing, window: &mut Window, cx: &mut Context<Self>) {
        let Some(door) = self.voice.door.clone() else {
            cx.background_spawn(async move {
                drop(hearing);
            })
            .detach();
            self.voice.phase = Phase::Reason(Reason::Unavailable);
            cx.notify();
            return;
        };
        let Some(session) = self.voice.for_session else {
            cx.background_spawn(async move {
                drop(hearing);
            })
            .detach();
            self.voice.phase = Phase::Idle;
            cx.notify();
            return;
        };
        let pack = voice_pack();
        let lang = ade_voice::lang_for(ade_words::tongue().code());
        self.voice.phase = Phase::Working;
        cx.notify();
        let heard = cx.background_spawn(async move {
            match hearing.take() {
                Err(fail) => Err(fail),
                Ok(pcm) => Ok(door.recognize(pack, lang, &pcm)),
            }
        });
        self.voice.work = Some(cx.spawn_in(window, async move |this, cx| {
            let heard = heard.await;
            this.update_in(cx, |view, window, cx| {
                view.voice.work = None;
                match heard {
                    Err(HearFail::NoDevice) => {
                        view.voice.phase = Phase::Reason(Reason::NoMicrophone);
                    }
                    Err(HearFail::NoPermission) => {
                        view.voice.phase = Phase::Reason(Reason::NoPermission);
                    }
                    Err(HearFail::Unavailable) => {
                        view.voice.phase = Phase::Reason(Reason::Unavailable);
                    }
                    Ok(Ok(words)) if !words.trim().is_empty() => {
                        view.voice_insert(session, words, window, cx);
                        view.voice.phase = Phase::Idle;
                    }
                    Ok(Ok(_)) => view.voice.phase = Phase::Idle,
                    Ok(Err(SayFail::NoPack)) => {
                        view.voice.phase = Phase::Reason(Reason::Unavailable);
                    }
                    Ok(Err(SayFail::BadPack)) => {
                        if let Some(door) = &view.voice.door {
                            door.forget(pack);
                        }
                        view.voice.phase = Phase::Reason(Reason::Damaged);
                    }
                    Ok(Err(_)) => view.voice.phase = Phase::Reason(Reason::Failed),
                }
                if view.voice.held && matches!(view.voice.phase, Phase::Idle) {
                    view.voice_down(window, cx);
                } else {
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    fn voice_download(
        &mut self,
        door: Door,
        pack: Pack,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let going = Arc::new(Going::default());
        self.voice.going = Some(Arc::clone(&going));
        self.voice.phase = Phase::Downloading;
        cx.notify();
        self.voice.tells = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(VOICE_TELLS).await;
                let done = this
                    .update(cx, |view, cx| {
                        cx.notify();
                        view.voice
                            .going
                            .as_ref()
                            .is_none_or(|going| going.percent() >= 100)
                    })
                    .unwrap_or(true);
                if done {
                    break;
                }
            }
        }));
        let brought = cx.background_spawn(async move { door.ensure(pack, &going) });
        self.voice.work = Some(cx.spawn_in(window, async move |this, cx| {
            let result = brought.await;
            this.update_in(cx, |view, window, cx| {
                view.voice.tells = None;
                view.voice.going = None;
                view.voice.work = None;
                match result {
                    Ok(()) if view.voice.held => {
                        view.voice.phase = Phase::Idle;
                        view.voice_down(window, cx);
                    }
                    Ok(()) => view.voice.phase = Phase::Idle,
                    Err(FetchFail::Cancelled) if view.voice.held => {
                        view.voice.phase = Phase::Idle;
                        view.voice_down(window, cx);
                    }
                    Err(FetchFail::Cancelled) => {
                        view.voice.phase = Phase::Reason(Reason::Cancelled);
                    }
                    Err(FetchFail::Offline) => {
                        view.voice.phase = Phase::Reason(Reason::NoNetwork);
                    }
                    Err(FetchFail::Damaged) => {
                        view.voice.phase = Phase::Reason(Reason::Damaged);
                    }
                    Err(_) => view.voice.phase = Phase::Reason(Reason::Failed),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    pub(super) fn voice_cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(going) = &self.voice.going {
            going.cancel();
        }
        self.voice.held = false;
        if matches!(self.voice.phase, Phase::Downloading) {
            self.voice.phase = Phase::Reason(Reason::Cancelled);
        }
        cx.notify();
    }

    fn voice_insert(
        &mut self,
        session: SessionId,
        heard: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = |current: String| {
            if current.is_empty() {
                heard.clone()
            } else if current.ends_with(|c: char| c.is_whitespace()) {
                format!("{current}{heard}")
            } else {
                format!("{current} {heard}")
            }
        };
        if self.shown == Some(session) {
            let current = self.composer.read(cx).value().to_string();
            self.write_words(next(current), window, cx);
        } else {
            let (text, goal) = self.drafts.of(session);
            self.drafts.put(session, next(text), goal);
        }
        self.keep_unsent(session, cx);
    }

    fn voice_door(&mut self, cx: &App) -> Option<&Door> {
        if self.voice.door.is_none() {
            let home = self.cockpit.read(cx).data_home().or_else(|| {
                crate::storage::default_path()
                    .and_then(|path| path.parent().map(|folder| folder.to_path_buf()))
            });
            if let Some(home) = home {
                self.voice.door = Some(Door::new(home));
            }
        }
        self.voice.door.as_ref()
    }
}

fn voice_pack() -> Pack {
    ade_voice::pack_for(ade_words::tongue().code())
}
