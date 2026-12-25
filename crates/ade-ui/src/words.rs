use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Hsla, div, transparent_black};

use crate::fill;
use crate::look::ActiveLook as _;
use crate::tokens::{kit, press};
use crate::widgets::{Idle as _, inline_icon};

pub trait Words: Sized {
    fn word(self, ink: Hsla, cx: &App) -> Self;
    fn word_once_moved(self, has_moved: bool, ink: Hsla, cx: &App) -> Self;
    fn commit(self, disabled: bool, cx: &App) -> Self;
    fn first(self, leads: bool, disabled: bool, cx: &App) -> Self;
    fn at_rest(self, cx: &App) -> Self;
    fn control(self, cx: &App) -> Self;
    fn offered(self, ink: Hsla, cx: &App) -> Self;
    fn bright(self, cx: &App) -> Self;
    fn opens(self, cx: &App) -> Self;
}

fn ground(share: f32, cx: &App) -> Hsla {
    cx.theme().foreground.opacity(share / kit::BUTTON_SHARE)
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

    fn word_once_moved(self, has_moved: bool, ink: Hsla, cx: &App) -> Self {
        if has_moved {
            return self.word(ink, cx);
        }
        self.custom(
            ButtonCustomVariant::new(cx)
                .foreground(ink)
                .hover_foreground(ink)
                .hover(transparent_black())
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

    fn first(self, leads: bool, disabled: bool, cx: &App) -> Self {
        match leads || disabled {
            true => self.commit(disabled, cx),
            false => self.offered(cx.theme().foreground, cx),
        }
    }

    fn at_rest(self, cx: &App) -> Self {
        self.word(fill::off(cx), cx)
    }

    fn control(self, cx: &App) -> Self {
        self.word(fill::control(cx), cx)
            .font_weight(FontWeight::NORMAL)
    }

    fn offered(self, ink: Hsla, cx: &App) -> Self {
        self.custom(
            ButtonCustomVariant::new(cx)
                .color(ground(cx.look().shares.offered, cx))
                .foreground(ink)
                .hover_foreground(ink)
                .hover(fill::menu_row(cx))
                .active(fill::pressed(cx)),
        )
        .font_weight(FontWeight::SEMIBOLD)
    }

    fn bright(self, cx: &App) -> Self {
        let (ground, ink) = (cx.theme().foreground, cx.theme().background);
        self.custom(
            ButtonCustomVariant::new(cx)
                .foreground(ink)
                .hover_foreground(ink)
                .hover(fill::control(cx))
                .active(cx.theme().muted_foreground),
        )
        .bg(ground)
        .font_weight(FontWeight::MEDIUM)
    }

    fn opens(self, cx: &App) -> Self {
        let sign = inline_icon(IconName::ChevronDown).text_color(fill::idle(cx));
        self.child(div().ml(-press::NEARER).mr(-press::NEARER).child(sign))
    }
}
