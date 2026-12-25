use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, div};

use super::grid::Grid;
use super::{Difference, Pair, VariantsPage};
use crate::commits::changed;
use crate::ids;
use crate::tokens::{Type, space};

fn quiet(text: &'static str, cx: &Context<VariantsPage>) -> AnyElement {
    let text = SharedString::from(text);
    div()
        .py(space::S6)
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(text.clone())
        .test_text(text)
        .into_any_element()
}

pub(super) fn shown(
    _: &VariantsPage,
    pair: &Pair,
    grid: Grid,
    cx: &Context<VariantsPage>,
) -> impl IntoElement + use<> {
    let page: Div = v_flex().w_full();
    let page = match &pair.difference {
        Difference::Looks => page,
        Difference::CannotBeRead => page.child(quiet(say::variants::folder_is_gone(), cx)),
        Difference::Is(files) if files.is_empty() => {
            page.child(quiet(say::variants::no_difference(), cx))
        }
        Difference::Is(files) => page
            .mx(-grid.edge)
            .children(files.iter().map(|file| changed(file, cx))),
    };
    page.id(ids::VARIANTS_DIFF).test_support()
}
