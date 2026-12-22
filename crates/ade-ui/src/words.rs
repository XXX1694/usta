use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Hsla, div};

use crate::fill;
use crate::tokens::{mix, press};
use crate::widgets::{Idle as _, inline_icon};

const NEAR: f32 = 0.7;
const KIT_SHARE: f32 = 0.2;
const RESTING: f32 = 0.09;
const OFFERED: f32 = 0.11;

pub trait Words: Sized {
    fn word(self, ink: Hsla, cx: &App) -> Self;
    fn commit(self, disabled: bool, cx: &App) -> Self;
    fn at_rest(self, cx: &App) -> Self;
    fn receding(self, near: f32, cx: &App) -> Self;
    fn offered(self, ink: Hsla, cx: &App) -> Self;
    fn opens(self, cx: &App) -> Self;
}

fn ground(share: f32, cx: &App) -> Hsla {
    cx.theme().foreground.opacity(share / KIT_SHARE)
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
            return self.at_rest(cx).idle(cx, true);
        }
        self.primary().font_weight(FontWeight::SEMIBOLD)
    }

    fn at_rest(self, cx: &App) -> Self {
        let ink = fill::idle(cx);
        self.custom(
            ButtonCustomVariant::new(cx)
                .color(ground(RESTING, cx))
                .foreground(ink)
                .hover_foreground(ink)
                .hover(fill::hover(cx))
                .active(fill::hover(cx)),
        )
        .font_weight(FontWeight::MEDIUM)
    }

    fn receding(self, near: f32, cx: &App) -> Self {
        let ink = mix(fill::idle(cx), cx.theme().foreground, near * NEAR);
        self.word(ink, cx).font_weight(FontWeight::NORMAL)
    }

    fn offered(self, ink: Hsla, cx: &App) -> Self {
        self.custom(
            ButtonCustomVariant::new(cx)
                .color(ground(OFFERED, cx))
                .foreground(ink)
                .hover_foreground(ink)
                .hover(fill::menu_row(cx))
                .active(fill::pressed(cx)),
        )
        .font_weight(FontWeight::SEMIBOLD)
    }

    fn opens(self, cx: &App) -> Self {
        let sign = inline_icon(IconName::ChevronDown).text_color(fill::idle(cx));
        self.child(div().ml(-press::NEARER).mr(-press::NEARER).child(sign))
    }
}
