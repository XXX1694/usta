use std::ops::Range;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, TestSupportExt, div};

use super::found::{FileFace, LineFace};
use crate::files::{bold, mark_ink};
use crate::tokens::{Type, size, space};
use crate::widgets::row_icon;
use crate::{fill, ids};

fn line() -> Div {
    h_flex()
        .flex_1()
        .min_w_0()
        .h(size::TITLE_LINE)
        .gap(space::S3)
}

fn cut(places: &[Range<usize>], length: usize) -> impl Iterator<Item = Range<usize>> {
    let inside = places.iter().filter(move |place| place.end <= length);
    inside.cloned()
}

pub(super) fn nothing_line(told: &SharedString, cx: &App) -> Div {
    line().child(
        div()
            .id(ids::PALETTE_NOTHING)
            .min_w_0()
            .truncate()
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(told.clone())
            .test_support(),
    )
}

pub(super) fn instead_line(label: &SharedString, sign: &'static str, cx: &App) -> Div {
    line()
        .child(
            div()
                .id(ids::PALETTE_NOTHING)
                .flex_1()
                .min_w_0()
                .truncate()
                .type_body()
                .child(label.clone())
                .test_support(),
        )
        .child(
            div()
                .flex_none()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(sign),
        )
}

impl FileFace {
    pub(super) fn row(&self, cx: &App) -> Div {
        let quiet = cx.theme().muted_foreground;
        let letters = cut(&self.letters, self.name.len());
        let mark = self.mark;
        line()
            .pl(space::S3 * self.depth as f32)
            .children(
                self.is_a_file
                    .then(|| row_icon(IconName::File).text_color(quiet)),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .child(bold(&self.name, letters)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_meta()
                    .text_color(quiet)
                    .child(self.folder.clone()),
            )
            .children(self.who.clone().map(|who| {
                div()
                    .flex_none()
                    .type_meta()
                    .text_color(fill::idle(cx))
                    .child(who)
            }))
            .children(mark.map(|mark| {
                div()
                    .flex_none()
                    .type_meta()
                    .text_color(mark_ink(Some(mark), cx))
                    .child(mark.letter())
            }))
    }
}

impl LineFace {
    pub(super) fn row(&self, cx: &App) -> Div {
        line()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_code()
                    .child(bold(&self.code, cut(&self.lit, self.code.len()))),
            )
            .child(
                div()
                    .flex_none()
                    .type_meta()
                    .tabular()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.place.clone()),
            )
    }
}
