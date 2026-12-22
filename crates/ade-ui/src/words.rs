use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Hsla, SharedString};

use crate::fill;
use crate::tokens::press;
use crate::widgets::Idle as _;

pub trait Words: Sized {
    fn word(self, ink: Hsla, cx: &App) -> Self;
    fn commit(self, disabled: bool, cx: &App) -> Self;
    fn receding(self, group: impl Into<SharedString>, near: bool, cx: &App) -> Self;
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
        .active(|word| word.top(press::DEPTH))
    }

    fn commit(self, disabled: bool, cx: &App) -> Self {
        if disabled {
            return self
                .word(fill::idle(cx), cx)
                .idle(cx, true)
                .font_weight(FontWeight::MEDIUM);
        }
        self.primary()
            .font_weight(FontWeight::SEMIBOLD)
            .active(|block| block.top(press::DEPTH))
    }

    fn receding(self, group: impl Into<SharedString>, near: bool, cx: &App) -> Self {
        let lit = cx.theme().muted_foreground;
        let rest = if near { lit } else { fill::idle(cx) };
        self.word(rest, cx)
            .font_weight(FontWeight::NORMAL)
            .group_hover(group.into(), move |word| word.text_color(lit))
    }
}
