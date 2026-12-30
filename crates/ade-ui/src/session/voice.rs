use std::sync::Arc;

use ade_core::SessionId;
use ade_voice::{Door, FetchFail, Going, HearFail, Hearing, Pack, SayFail};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, KeyDownEvent, KeyUpEvent, MouseButton, SharedString, Stateful, Task,
    Window, div,
};

use super::SessionView;
use crate::ids;
use crate::tokens::motion::VOICE_TELLS;
use crate::tokens::{Type, space};
use crate::words::Words as _;

#[derive(Default)]
pub(super) struct Voice {
    phase: Phase,
    held: bool,
    for_session: Option<SessionId>,
    door: Option<Door>,
    going: Option<Arc<Going>>,
    hearing: Option<Hearing>,
    work: Option<Task<()>>,
    tells: Option<Task<()>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Downloading,
    Listening,
    Working,
    Reason(Reason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    NoNetwork,
    NoMicrophone,
    NoPermission,
    Unavailable,
    Damaged,
    Failed,
    Cancelled,
}

impl Reason {
    fn words(self) -> &'static str {
        match self {
            Reason::NoNetwork => say::voice::no_network(),
            Reason::NoMicrophone => say::voice::no_microphone(),
            Reason::NoPermission => say::voice::no_permission(),
            Reason::Unavailable => say::voice::unavailable(),
            Reason::Damaged => say::voice::damaged(),
            Reason::Failed => say::voice::failed(),
            Reason::Cancelled => say::voice::cancel_download(),
        }
    }
}

impl SessionView {
    pub(super) fn voice_control(&self, cx: &Context<Self>) -> AnyElement {
        let listening = matches!(self.voice.phase, Phase::Listening | Phase::Working);
        let tip = match &self.voice.phase {
            Phase::Reason(reason) => reason.words().into(),
            Phase::Downloading => say::voice::downloading(
                self.voice
                    .going
                    .as_ref()
                    .map(|going| going.percent())
                    .unwrap_or(0),
            ),
            Phase::Listening => say::voice::listening().into(),
            Phase::Working => say::voice::working().into(),
            Phase::Idle => say::voice::mic_also().into(),
        };
        let ink = if listening {
            cx.theme().ring
        } else {
            cx.theme().muted_foreground
        };
        div()
            .id(ids::COMPOSER_MIC)
            .flex_none()
            .aria_label(say::voice::mic())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, window, cx| view.voice_down(window, cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, _, window, cx| view.voice_up(window, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _, window, cx| view.voice_up(window, cx)),
            )
            .child(
                Button::new(ids::COMPOSER_MIC_MARK)
                    .icon(IconName::Mic)
                    .word(ink, cx)
                    .tooltip(tip),
            )
            .into_any_element()
    }

    pub(super) fn voice_strip(&self, cx: &Context<Self>) -> Option<Stateful<gpui_kit::Div>> {
        let (words, cancel) = match &self.voice.phase {
            Phase::Idle => return None,
            Phase::Downloading => {
                let percent = self
                    .voice
                    .going
                    .as_ref()
                    .map(|going| going.percent())
                    .unwrap_or(0);
                (
                    say::voice::downloading(percent),
                    Some(say::voice::cancel_download()),
                )
            }
            Phase::Listening => (say::voice::listening().into(), None),
            Phase::Working => (say::voice::working().into(), None),
            Phase::Reason(reason) => (reason.words().into(), None),
        };
        Some(
            h_flex()
                .id(ids::COMPOSER_VOICE)
                .w_full()
                .gap(space::S2)
                .px(space::S1)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .type_meta()
                        .text_color(cx.theme().muted_foreground)
                        .child(SharedString::from(words)),
                )
                .when_some(cancel, |row, cancel| {
                    row.child(
                        Button::new(ids::COMPOSER_VOICE_CANCEL)
                            .label(cancel)
                            .word(cx.theme().muted_foreground, cx)
                            .on_click(cx.listener(|view, _, _, cx| view.voice_cancel(cx))),
                    )
                }),
        )
    }

    pub(super) fn voice_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key == "f4" && !event.keystroke.modifiers.modified() {
            if !event.is_held {
                self.voice_down(window, cx);
            }
            cx.stop_propagation();
        }
    }

    pub(super) fn voice_key_up(
        &mut self,
        event: &KeyUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key == "f4" {
            self.voice_up(window, cx);
        }
    }

    fn voice_down(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.voice.held = true;
        let downloading = matches!(self.voice.phase, Phase::Downloading)
            && self
                .voice
                .going
                .as_ref()
                .is_none_or(|going| !going.is_cancelled());
        if matches!(self.voice.phase, Phase::Listening | Phase::Working)
            || downloading
            || self.voice.work.is_some()
        {
            return;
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
        self.voice.phase = Phase::Listening;
        cx.notify();
        let open = cx.background_spawn(async move { door.hear() });
        self.voice.work = Some(cx.spawn_in(window, async move |this, cx| {
            let result = open.await;
            this.update_in(cx, |view, _, cx| {
                view.voice.work = None;
                if !view.voice.held {
                    if matches!(view.voice.phase, Phase::Listening) {
                        view.voice.phase = Phase::Idle;
                    }
                    cx.notify();
                    return;
                }
                match result {
                    Ok(hearing) => {
                        view.voice.hearing = Some(hearing);
                        view.voice.phase = Phase::Listening;
                    }
                    Err(HearFail::NoDevice) => {
                        view.voice.phase = Phase::Reason(Reason::NoMicrophone);
                    }
                    Err(HearFail::NoPermission) => {
                        view.voice.phase = Phase::Reason(Reason::NoPermission);
                    }
                    Err(HearFail::Unavailable) => {
                        view.voice.phase = Phase::Reason(Reason::Unavailable);
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn voice_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.voice.held = false;
        if !matches!(self.voice.phase, Phase::Listening) {
            return;
        }
        let Some(hearing) = self.voice.hearing.take() else {
            self.voice.phase = Phase::Idle;
            cx.notify();
            return;
        };
        let Some(door) = self.voice.door.clone() else {
            self.voice.phase = Phase::Reason(Reason::Unavailable);
            cx.notify();
            return;
        };
        let Some(session) = self.voice.for_session else {
            self.voice.phase = Phase::Idle;
            cx.notify();
            return;
        };
        let pack = voice_pack();
        let lang = ade_voice::lang_for(ade_words::tongue().code());
        self.voice.phase = Phase::Working;
        cx.notify();
        let pcm = cx.background_spawn(async move {
            let pcm = hearing.take();
            (door.recognize(pack, lang, &pcm), pcm.len())
        });
        self.voice.work = Some(cx.spawn_in(window, async move |this, cx| {
            let (text, _) = pcm.await;
            this.update_in(cx, |view, window, cx| {
                view.voice.work = None;
                match text {
                    Ok(words) if !words.trim().is_empty() => {
                        view.voice_insert(session, words, window, cx);
                        view.voice.phase = Phase::Idle;
                    }
                    Ok(_) => view.voice.phase = Phase::Idle,
                    Err(SayFail::NoPack) => {
                        view.voice.phase = Phase::Reason(Reason::Unavailable);
                    }
                    Err(SayFail::BadPack) => {
                        if let Some(door) = &view.voice.door {
                            door.forget(pack);
                        }
                        view.voice.phase = Phase::Reason(Reason::Damaged);
                    }
                    Err(_) => view.voice.phase = Phase::Reason(Reason::Failed),
                }
                cx.notify();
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

    fn voice_cancel(&mut self, cx: &mut Context<Self>) {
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
