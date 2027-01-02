use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App};

use crate::fill;
use crate::widgets::{dot, inline_icon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrSign {
    Goes,
    Mends,
    NeedsYou,
    Passed,
    Ended,
    NothingToFix,
}

pub(crate) fn sign(sign: PrSign, is_dim: bool, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let quiet = theme.muted_foreground;
    let (icon, ink) = match sign {
        PrSign::Goes => return dot(quiet).into_any_element(),
        PrSign::Mends if is_dim => return dot(quiet).into_any_element(),
        PrSign::Mends => return dot(theme.primary).into_any_element(),
        PrSign::NeedsYou if is_dim => return dot(quiet).into_any_element(),
        PrSign::NeedsYou => return dot(fill::waiting(cx)).into_any_element(),
        PrSign::Passed if is_dim => (IconName::Check, quiet),
        PrSign::Passed => (IconName::Check, theme.success),
        PrSign::Ended => (IconName::Check, quiet),
        PrSign::NothingToFix => (IconName::Minus, quiet),
    };
    inline_icon(icon)
        .flex_none()
        .text_color(ink)
        .into_any_element()
}
