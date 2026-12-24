use ade_draw::{Figure, Ink, Reading, Stop};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, PathBuilder, SharedString, Window, div, px};

use super::ink::ink;
use super::paint::Easel;
use crate::tokens::{Type, radius, reading, space};

impl Easel<'_> {
    pub(super) fn cross(&self, stop: &Stop, window: &mut Window, cx: &App) {
        let Some((from, to)) = stop.line else {
            return;
        };
        let mut path = PathBuilder::stroke(px(1.));
        path.move_to(self.at(from));
        path.line_to(self.at(to));
        if let Ok(path) = path.build() {
            window.paint_path(path, ink(Ink::Idle, cx));
        }
    }

    pub(super) fn dots(&self, stop: &Stop, window: &mut Window, cx: &App) {
        for (at, own) in &stop.dots {
            self.disc(*at, reading::EDGE, ink(Ink::Ground, cx), window);
            self.disc(*at, reading::DOT, ink(*own, cx), window);
        }
    }
}

fn line(reading: &Reading, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .gap(space::S2)
        .items_center()
        .children(reading.ink.map(|own| {
            div()
                .flex_none()
                .w(reading::KEY)
                .h(reading::KEY_LINE)
                .bg(ink(own, cx))
        }))
        .child(
            div()
                .type_note()
                .text_color(theme.foreground)
                .child(SharedString::from(reading.value.clone())),
        )
        .child(
            div()
                .type_note()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(reading.name.clone())),
        )
}

pub(super) fn reading(stop: &Stop, figure: &Figure, scale: f32, cx: &App) -> Div {
    let theme = cx.theme();
    let (x, y) = (stop.at.x * scale, stop.at.y * scale);
    let is_early = x < figure.width * scale / 2.0;
    div()
        .absolute()
        .top(px(y.max(0.0)))
        .map(|card| {
            if is_early {
                card.left(px(x + reading::BESIDE))
            } else {
                card.right(px(figure.width * scale - x + reading::BESIDE))
            }
        })
        .child(
            v_flex()
                .px(space::S3)
                .py(space::S2)
                .rounded(radius::LG)
                .bg(theme.popover)
                .border_1()
                .border_color(theme.border)
                .whitespace_nowrap()
                .child(
                    div()
                        .type_note()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(stop.title.clone())),
                )
                .children(stop.readings.iter().map(|reading| line(reading, cx))),
        )
}
