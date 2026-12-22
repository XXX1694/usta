use gpui_kit::base::{Tab, Tabs};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Hsla, SharedString, Window, div};

use crate::fill;
use crate::theme::layout;
use crate::tokens::{Type, inner_ring, radius, size, space};

pub struct Segment {
    label: SharedString,
    count: Option<(usize, Hsla)>,
}

impl Segment {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            count: None,
        }
    }

    pub fn counted(mut self, count: usize, color: Hsla) -> Self {
        self.count = (count > 0).then_some((count, color));
        self
    }
}

pub fn segmented(
    id: &'static str,
    segments: impl IntoIterator<Item = Segment>,
    selected: usize,
    pick: impl Fn(&usize, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> Tabs {
    let theme = cx.theme();
    let segments: Vec<Segment> = segments.into_iter().collect();
    let count = segments.len();
    let bright = theme.foreground;
    let quiet = theme.muted_foreground;
    let lifted = fill::selected(cx);
    let focus = inner_ring(theme.ring);
    let corner = radius::MD - space::S0_5 - layout::HAIRLINE;
    Tabs::new(id)
        .flex()
        .flex_none()
        .items_center()
        .h(size::ROW_SM)
        .p(space::S0_5)
        .gap(space::S0_5)
        .rounded(radius::MD)
        .border_1()
        .border_color(theme.border)
        .bg(fill::inset(cx))
        .children(segments.into_iter().enumerate().map(|(at, segment)| {
            let pick = pick.clone();
            let focus = focus.clone();
            Tab::new(at)
                .selected(at == selected)
                .set_position(at + 1, count)
                .accessibility_label(segment.label.clone())
                .on_click(move |_, window, cx| pick(&at, window, cx))
                .h_full()
                .px(space::S2 + space::S0_5)
                .rounded(corner)
                .text_color(quiet)
                .hover(move |tab| tab.text_color(bright))
                .focus_visible(move |tab| tab.shadow(focus.clone()))
                .styles(move |styles| styles.selected(move |tab| tab.bg(lifted).text_color(bright)))
                .child(
                    h_flex()
                        .gap(space::S1)
                        .type_meta()
                        .whitespace_nowrap()
                        .font_medium()
                        .child(segment.label)
                        .children(segment.count.map(|(count, color)| {
                            div()
                                .text_color(color)
                                .child(SharedString::from(count.to_string()))
                        })),
                )
        }))
}
