use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{IndentInline, OutdentInline, Textarea, TextareaState};
use gpui_kit::component::{Size, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Entity, SharedString, Stateful, div};

use crate::tokens::{Type, size, space};
use crate::voice::{Spoken as _, Spot};

pub(super) const REPLY_LINES: usize = 4;

pub(super) fn on_its_last_line(button: Button) -> Div {
    let line = size::BODY_LINE.px() + Size::Medium.input_py() * 2.;
    h_flex().flex_none().h(line).child(button)
}

pub(super) fn written(
    id: ElementId,
    words: &Entity<TextareaState>,
    label: impl Into<SharedString>,
    sent: bool,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let ring = theme.ring;
    let input = Textarea::new(words)
        .aria_label(label)
        .appearance(false)
        .type_body()
        .disabled(sent);
    let field = div().flex_1().min_w_0().ml(-size::FIELD_INSET).child(input);
    let field = match sent {
        true => field,
        false => field.spoken(Spot::text(id.clone(), words), cx),
    };
    h_flex()
        .id(id)
        .capture_action(|_: &IndentInline, window, cx| {
            window.focus_next(cx);
            cx.stop_propagation();
        })
        .capture_action(|_: &OutdentInline, window, cx| {
            window.focus_prev(cx);
            cx.stop_propagation();
        })
        .w_full()
        .items_end()
        .pb(space::S1)
        .gap(space::S2)
        .border_b_1()
        .border_color(theme.input)
        .in_focus(move |line| line.border_color(ring))
        .child(field)
}
