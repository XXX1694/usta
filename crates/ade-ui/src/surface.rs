use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Stateful, Window};

use crate::fill;
use crate::motion::hover_fill;
use crate::tokens::{glow, radius, size, space};
use crate::widgets::waiting_border;

pub trait Card: Styled + Sized {
    fn card(self, cx: &App) -> Self {
        let theme = cx.theme();
        self.p(space::CARD)
            .rounded(radius::LG)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
    }

    fn waiting_card(self, waiting: bool, cx: &App) -> Self {
        let card = self.card(cx).border_color(waiting_border(waiting, cx));
        if waiting {
            card.shadow(glow(cx.theme().ring))
        } else {
            card
        }
    }
}

impl<T: Styled> Card for T {}

pub fn row_frame() -> Div {
    h_flex()
        .h(size::ROW)
        .px(space::S3)
        .gap(space::S2)
        .rounded(radius::MD)
}

pub fn list_row(
    id: impl Into<ElementId>,
    selected: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let (shown, track) = hover_fill(&id, fill::hover(cx), window, cx);
    row_frame()
        .id(id)
        .cursor_pointer()
        .bg(if selected { fill::selected(cx) } else { shown })
        .on_hover(track)
}
