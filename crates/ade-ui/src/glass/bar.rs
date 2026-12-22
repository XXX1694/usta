use ade_devices::live::{Button as Hardware, State};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Hsla, SharedString, TestSupportExt, div};

use super::screen::Screen;
use crate::fill;
use crate::ids;
use crate::surface::Card;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{dot, row_icon};

const LIVE: &str = "Live";
const STILL: &str = "Still";
const STILL_NOTE: &str = "Nothing changes on the screen";
const TYPING: &str = "Keys go to the screen, Esc leaves it";
const LOST: &str = "The live picture is lost";
const RETRYING: &str = "The live picture is lost, trying again";
const CLOSED: &str = "The screen is closed";

struct Said {
    word: SharedString,
    note: Option<SharedString>,
    color: Hsla,
}

fn hardware(button: Hardware) -> (&'static str, &'static str, IconName) {
    match button {
        Hardware::Home => ("home", "Home", IconName::House),
        Hardware::Lock => ("lock", "Lock", IconName::Lock),
        Hardware::Back => ("back", "Back", IconName::ArrowLeft),
        Hardware::Recents => ("recents", "Recent apps", IconName::GalleryHorizontalEnd),
    }
}

impl Screen {
    fn said(&self, focused: bool, cx: &Context<Self>) -> Said {
        let theme = cx.theme();
        let quiet = |word: SharedString| Said {
            word,
            note: None,
            color: fill::idle(cx),
        };
        match &self.status().state {
            State::Starting(_) => quiet("Starting".into()),
            State::Closed(_) => quiet("Closed".into()),
            State::Lost { .. } => Said {
                color: theme.danger,
                ..quiet("Lost".into())
            },
            State::Live if focused => Said {
                word: TYPING.into(),
                note: None,
                color: theme.primary,
            },
            State::Live if self.is_still() => Said {
                note: Some(STILL_NOTE.into()),
                ..quiet(STILL.into())
            },
            State::Live => Said {
                color: theme.success,
                ..quiet(LIVE.into())
            },
        }
    }

    pub(super) fn bar(&self, focused: bool, cx: &Context<Self>) -> AnyElement {
        let said = self.said(focused, cx);
        let muted = cx.theme().muted_foreground;
        let source = &self.status().source;
        let second = source.not_the_best.clone().map(|why| {
            div()
                .id(ids::live_source(&self.key))
                .min_w_0()
                .truncate()
                .text_color(fill::idle(cx))
                .child(SharedString::from(source.name.clone()))
                .tooltip(move |window, cx| Tooltip::new(why.clone()).build(window, cx))
                .test_support()
        });
        let state = h_flex()
            .id(ids::live_state(&self.key))
            .min_w_0()
            .gap(space::S2)
            .child(dot(said.color))
            .child(div().min_w_0().truncate().child(said.word))
            .when_some(said.note, |state, note| {
                state.tooltip(move |window, cx| Tooltip::new(note.clone()).build(window, cx))
            })
            .test_support();
        h_flex()
            .flex_none()
            .w_full()
            .h(size::ROW)
            .gap(space::S3)
            .type_meta()
            .text_color(muted)
            .child(state)
            .children(second)
            .child(div().flex_1())
            .children(self.buttons(cx))
            .into_any_element()
    }

    fn buttons(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        if !self.can_be_touched() {
            return None;
        }
        let grip = &self.status().source.grip;
        let pushed = grip.buttons.iter().map(|button| {
            let button = *button;
            let (name, label, icon) = hardware(button);
            self.tool(name, label, icon)
                .on_click(cx.listener(move |this, _, _, _| this.push(button)))
        });
        let turned = grip.turns.then(|| {
            self.tool("turn", "Turn", IconName::RotateCwSquare)
                .on_click(cx.listener(|this, _, _, _| this.turn()))
        });
        let row = h_flex().flex_none().gap(space::S1);
        Some(row.children(pushed).children(turned))
    }

    fn tool(&self, name: &str, label: &'static str, icon: IconName) -> Button {
        Button::new(ids::live_button(&self.key, name))
            .ghost()
            .icon(row_icon(icon))
            .tooltip(label)
    }

    pub(super) fn notice(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let (title, note, again) = match &self.status().state {
            State::Live => return None,
            State::Starting(step) => return Some(self.starting(step, cx)),
            State::Lost {
                why,
                retrying: true,
            } => (RETRYING, why, false),
            State::Lost {
                why,
                retrying: false,
            } => (LOST, why, true),
            State::Closed(why) => (CLOSED, why, false),
        };
        let restart = again.then(|| {
            Button::new(ids::live_restart(&self.key))
                .outline()
                .label("Restart")
                .on_click(cx.listener(|this, _, _, _| this.live().restart()))
        });
        let card = v_flex()
            .card(cx)
            .max_w(width::NOTE)
            .items_center()
            .text_center()
            .gap(space::CARD_GAP)
            .child(div().font_medium().child(title))
            .child(
                div()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(note.clone())),
            )
            .children(restart);
        Some(centred(card))
    }

    fn starting(&self, step: &str, cx: &Context<Self>) -> AnyElement {
        centred(
            div()
                .max_w(width::NAME)
                .text_center()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(step.to_owned())),
        )
    }
}

fn centred(content: impl IntoElement) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(space::S4)
        .child(content)
        .into_any_element()
}
