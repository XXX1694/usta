mod hold;

use std::sync::Arc;

use ade_core::SessionId;
use ade_voice::{Door, Going, Hearing};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, KeyDownEvent, KeyUpEvent, Modifiers, MouseButton, SharedString, Stateful,
    Task, Window, div,
};

use super::SessionView;
use crate::ids;
use crate::tokens::{Type, space};
use crate::words::Words as _;

#[derive(Default)]
pub(super) struct Voice {
    phase: Phase,
    held: bool,
    wave: u64,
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
    Opening,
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
        let listening = matches!(
            self.voice.phase,
            Phase::Opening | Phase::Listening | Phase::Working
        );
        let tip = match &self.voice.phase {
            Phase::Reason(reason) => reason.words().into(),
            Phase::Downloading => say::voice::downloading(
                self.voice
                    .going
                    .as_ref()
                    .map(|going| going.percent())
                    .unwrap_or(0),
            ),
            Phase::Opening | Phase::Listening => say::voice::listening().into(),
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
            Phase::Opening | Phase::Listening => (say::voice::listening().into(), None),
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
        if event.keystroke.key == "f4" && voice_mods_ok(&event.keystroke.modifiers) {
            if !event.is_held {
                self.voice_down(window, cx);
            }
            cx.stop_propagation();
        }
    }

    pub(crate) fn voice_key_up(
        &mut self,
        event: &KeyUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key == "f4" {
            self.voice_up(window, cx);
        }
    }

    pub(super) fn voice_window_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.voice.held
            || matches!(
                self.voice.phase,
                Phase::Opening | Phase::Listening | Phase::Working
            )
        {
            self.voice_up(window, cx);
        }
    }
}

fn voice_mods_ok(modifiers: &Modifiers) -> bool {
    !modifiers.control && !modifiers.alt && !modifiers.shift && !modifiers.platform
}
