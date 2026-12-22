use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Hsla};

use crate::fill;
use crate::tokens::mix;
use crate::widgets::{Idle as _, inline_icon};

const NEAR: f32 = 0.7;

pub trait Words: Sized {
    fn word(self, ink: Hsla, cx: &App) -> Self;
    fn commit(self, disabled: bool, cx: &App) -> Self;
    fn receding(self, near: f32, cx: &App) -> Self;
    fn opens(self, cx: &App) -> Self;
}

impl Words for Button {
    fn word(self, ink: Hsla, cx: &App) -> Self {
        let theme = cx.theme();
        self.custom(
            ButtonCustomVariant::new(cx)
                .foreground(ink)
                .hover_foreground(theme.foreground)
                .hover(fill::hover(cx))
                .active(fill::pressed(cx)),
        )
        .font_weight(FontWeight::MEDIUM)
    }

    fn commit(self, disabled: bool, cx: &App) -> Self {
        if disabled {
            return self
                .word(fill::idle(cx), cx)
                .idle(cx, true)
                .font_weight(FontWeight::MEDIUM);
        }
        self.primary().font_weight(FontWeight::SEMIBOLD)
    }

    fn receding(self, near: f32, cx: &App) -> Self {
        let ink = mix(fill::idle(cx), cx.theme().foreground, near * NEAR);
        self.word(ink, cx).font_weight(FontWeight::NORMAL)
    }

    fn opens(self, cx: &App) -> Self {
        self.child(inline_icon(IconName::ChevronDown).text_color(fill::idle(cx)))
    }
}
