use std::time::Duration;

use gpui_kit::base::text::{TextViewMotion, TextViewStyle};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, FontWeight, HighlightStyle, StyleRefinement, Styled, px, rems, transparent_black,
};

use crate::code::text_color;
use crate::fill;
use crate::offscreen::stretched;
use crate::tokens::{motion, radius, sheet, space};

const CODE_SHARE: f32 = 0.9;
const BODY: f32 = 16.;

fn heading(level: u8) -> StyleRefinement {
    let (size, line, weight) = match level {
        1 => (24., 32., FontWeight::SEMIBOLD),
        2 => (20., 28., FontWeight::SEMIBOLD),
        3 => (17., 27., FontWeight::SEMIBOLD),
        _ => (BODY, 27., FontWeight::SEMIBOLD),
    };
    StyleRefinement::default()
        .text_size(px(size))
        .line_height(px(line))
        .font_weight(weight)
}

pub(crate) fn setting(cx: &App) -> TextViewStyle {
    let theme = cx.theme();
    let clear = transparent_black();
    let mono = theme.mono_font_family.clone();
    let rem = f32::from(theme.font_size).max(1.);
    TextViewStyle::default()
        .with_dark(true)
        .with_foreground(theme.foreground)
        .with_muted_foreground(theme.muted_foreground)
        .with_link(theme.foreground)
        .with_link_hover(theme.primary)
        .with_selection(theme.selection)
        .with_border(theme.border)
        .with_code_background(fill::inset(cx))
        .with_paragraph_gap(rems(f32::from(sheet::HALF) / rem))
        .with_heading(heading)
        .with_inline_code(HighlightStyle {
            background_color: Some(clear),
            ..HighlightStyle::default()
        })
        .with_inline_code_style(
            StyleRefinement::default()
                .font_family(mono.clone())
                .text_size(px(BODY * CODE_SHARE))
                .text_color(text_color())
                .px(px(0.))
                .bg(clear),
        )
        .with_list_style(StyleRefinement::default().text_color(theme.muted_foreground))
        .with_code_block(
            StyleRefinement::default()
                .font_family(mono)
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(text_color())
                .bg(fill::inset(cx))
                .border_0()
                .rounded(radius::LG)
                .px(space::S4)
                .pb(space::S3),
        )
        .with_table(StyleRefinement::default().bg(clear).border_0())
        .with_table_head(
            StyleRefinement::default()
                .bg(clear)
                .text_color(theme.muted_foreground)
                .font_weight(FontWeight::MEDIUM),
        )
        .with_table_cell(
            StyleRefinement::default()
                .border_color(clear)
                .pl(px(0.))
                .pr(space::S5)
                .py(px(5.)),
        )
        .with_blockquote_style(
            StyleRefinement::default()
                .text_color(theme.muted_foreground)
                .border_color(theme.border),
        )
}

pub(crate) fn arriving(calm: bool) -> TextViewMotion {
    let length = if calm { Duration::ZERO } else { motion::WORDS };
    TextViewMotion::default()
        .with_stream_fade(stretched(length))
        .with_stream_fade_stagger(stretched(motion::WORD_STEP))
}
