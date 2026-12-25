use std::time::Duration;

use gpui_kit::base::text::{TextViewMotion, TextViewStyle};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, FontWeight, HighlightStyle, StyleRefinement, Styled, px, rems, transparent_black,
};

use crate::code::text_color;
use crate::fill;
use crate::look::ActiveLook as _;
use crate::offscreen::stretched;
use crate::tokens::{face, markdown, motion, radius, sheet, size, space};

fn heading(level: u8) -> StyleRefinement {
    let at = usize::from(level.max(1)) - 1;
    let (size, line) = markdown::HEADINGS
        .get(at)
        .copied()
        .unwrap_or((face::PROSE, size::PROSE_LINE));
    StyleRefinement::default()
        .text_size(size)
        .line_height(line)
        .font_weight(FontWeight::SEMIBOLD)
}

pub(crate) fn setting(cx: &App) -> TextViewStyle {
    let theme = cx.theme();
    let clear = transparent_black();
    let mono = theme.mono_font_family.clone();
    let rem = f32::from(theme.font_size).max(1.);
    TextViewStyle::default()
        .with_dark(cx.look().is_dark)
        .with_foreground(theme.foreground)
        .with_muted_foreground(theme.muted_foreground)
        .with_link(theme.foreground)
        .with_link_hover(theme.primary)
        .with_selection(theme.selection)
        .with_border(theme.border)
        .with_code_background(fill::inset(cx))
        .with_paragraph_gap(rems(f32::from(sheet::half()) / rem))
        .with_heading(heading)
        .with_inline_code(HighlightStyle {
            background_color: Some(clear),
            ..HighlightStyle::default()
        })
        .with_inline_code_style(
            StyleRefinement::default()
                .font_family(mono.clone())
                .text_size(markdown::INLINE_CODE)
                .text_color(text_color(cx))
                .px(px(0.))
                .bg(clear),
        )
        .with_list_style(StyleRefinement::default().text_color(theme.muted_foreground))
        .with_code_block(
            StyleRefinement::default()
                .font_family(mono)
                .text_size(face::META)
                .line_height(size::CODE_LINE)
                .text_color(text_color(cx))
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
                .justify_start()
                .text_size(markdown::CELL_TEXT)
                .line_height(size::TITLE_LINE)
                .pl(px(0.))
                .pr(space::S5)
                .py(markdown::CELL),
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
