use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyView, App, SharedString, Window, div};

use crate::text_size::within;
use crate::tokens::width;

pub(crate) fn words(words: impl Into<SharedString>) -> Tooltip {
    let words = words.into();
    Tooltip::element(move |window, _| {
        div()
            .max_w(within(width::TIP, window))
            .child(words.clone())
            .test_text(words.clone())
    })
}

pub(crate) fn shown(
    told: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let told = told.into();
    move |window, cx| words(told.clone()).build(window, cx)
}
