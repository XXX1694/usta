use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use ade_core::timeline::target_of;
use ade_core::{TraceEvent, TracePayload};
use gpui_kit::base::text::CodeBlock;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, HighlightStyle, Hsla, Pixels, SharedString, StyledText, div, rgb, transparent_black,
};

use crate::detail::{DetailLine, LineTone};
use crate::fill;
use crate::syntax::{Lang, Lexer, Spans, Token, highlight};
use crate::tokens::{Type, radius, size, space};

const TEXT: u32 = 0xd4d4d8;
const KEYWORD: u32 = 0xb4a1f0;
const STRING: u32 = 0x9fd19a;
const NUMBER: u32 = 0xe5b87c;
const FUNCTION: u32 = 0x7fb2f2;
const TYPE: u32 = 0xe8d58e;
const PROPERTY: u32 = 0xe6a3be;
const TAG: u32 = 0xec9a8a;
const COMMENT: u32 = 0x9a9aa4;
const OPERATOR: u32 = 0xa1a1aa;
const ADDED: u32 = 0x6fcf73;
const REMOVED: u32 = 0xe5636b;

const PAINT_CACHE: usize = 4_096;

pub const DIFF_TINT: f32 = 0.10;
const COMMAND_MARK: &str = "$ ";

type Highlighter = dyn Fn(&CodeBlock) -> Vec<(Range<usize>, HighlightStyle)> + Send + Sync;

pub fn text_color() -> Hsla {
    rgb(TEXT).into()
}

pub fn color(token: Token) -> Hsla {
    rgb(match token {
        Token::Keyword => KEYWORD,
        Token::String => STRING,
        Token::Number | Token::Constant => NUMBER,
        Token::Function => FUNCTION,
        Token::Type => TYPE,
        Token::Property | Token::Attribute => PROPERTY,
        Token::Tag => TAG,
        Token::Comment => COMMENT,
        Token::Operator | Token::Punctuation => OPERATOR,
        Token::Added => ADDED,
        Token::Removed => REMOVED,
    })
    .into()
}

fn style(token: Token) -> HighlightStyle {
    HighlightStyle {
        color: Some(color(token)),
        ..HighlightStyle::default()
    }
}

pub fn shifted(spans: Spans, by: usize) -> Spans {
    spans
        .into_iter()
        .map(|(range, token)| (range.start + by..range.end + by, token))
        .collect()
}

pub fn line_spans(lang: Option<Lang>, text: &str) -> Spans {
    lang.map(|lang| Lexer::new(lang).line(text))
        .unwrap_or_default()
}

pub fn styled(text: impl Into<SharedString>, spans: Spans) -> StyledText {
    StyledText::new(text).with_highlights(
        spans
            .into_iter()
            .map(|(range, token)| (range, style(token))),
    )
}

pub fn markdown_highlighter() -> Arc<Highlighter> {
    static SHARED: OnceLock<Arc<Highlighter>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            Arc::new(|block: &CodeBlock| {
                block
                    .lang()
                    .and_then(|lang| Lang::named(&lang))
                    .map(|lang| {
                        highlight(lang, block.code().as_ref())
                            .into_iter()
                            .map(|(range, token)| (range, style(token)))
                            .collect()
                    })
                    .unwrap_or_default()
            })
        })
        .clone()
}

fn sides(tone: LineTone, cx: &App) -> (Hsla, Option<Hsla>) {
    let theme = cx.theme();
    match tone {
        LineTone::Added => (theme.success, Some(theme.success.opacity(DIFF_TINT))),
        LineTone::Removed => (theme.danger, Some(theme.danger.opacity(DIFF_TINT))),
        LineTone::Plain | LineTone::Quiet => (transparent_black(), None),
    }
}

fn line_text(line: &DetailLine, lang: Option<Lang>, cx: &App) -> (Hsla, StyledText) {
    let theme = cx.theme();
    let text = if line.text.is_empty() {
        " "
    } else {
        line.text.as_str()
    };
    let (color, spans) = match line.tone {
        LineTone::Quiet => match text.strip_prefix(COMMAND_MARK) {
            Some(command) => (
                theme.muted_foreground,
                shifted(line_spans(Some(Lang::Shell), command), COMMAND_MARK.len()),
            ),
            None => (theme.muted_foreground, Spans::new()),
        },
        LineTone::Plain => (text_color(), line_spans(lang, text)),
        LineTone::Added | LineTone::Removed if lang.is_some() => {
            let sign = text.chars().next().map_or(0, char::len_utf8);
            (text_color(), shifted(line_spans(lang, &text[sign..]), sign))
        }
        LineTone::Added => (theme.success, Spans::new()),
        LineTone::Removed => (theme.danger, Spans::new()),
    };
    (color, styled(SharedString::from(text.to_owned()), spans))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gutter {
    pub width: Pixels,
    pub old: bool,
    pub new: bool,
}

pub fn gutter(numbers: impl IntoIterator<Item = (Option<u32>, Option<u32>)>) -> Gutter {
    let (mut old, mut new, mut top) = (false, false, 0u32);
    for (before, after) in numbers {
        old |= before.is_some();
        new |= after.is_some();
        top = top.max(before.unwrap_or(0)).max(after.unwrap_or(0));
    }
    let digits = top
        .checked_ilog10()
        .map_or(1, |log| log + 1)
        .max(GUTTER_DIGITS);
    Gutter {
        width: size::DIGIT * digits as f32 + space::S3,
        old,
        new,
    }
}

const GUTTER_DIGITS: u32 = 2;

pub fn line_number(line: Option<u32>, width: Pixels, cx: &App) -> Div {
    div()
        .flex_none()
        .w(width)
        .pr(space::S2)
        .text_right()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(
            line.map(|line| line.to_string()).unwrap_or_default(),
        ))
}

pub fn code_block(lines: &[DetailLine], lang: Option<Lang>, cx: &App) -> Div {
    let theme = cx.theme();
    let numbered = lines.iter().any(DetailLine::is_numbered);
    let gutter = gutter(lines.iter().map(|line| (line.old, line.new)));
    v_flex()
        .w_full()
        .min_w_0()
        .py(space::S2)
        .rounded(radius::LG)
        .overflow_hidden()
        .border_1()
        .border_color(theme.border)
        .bg(fill::inset(cx))
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .children(lines.iter().map(|line| {
            let (stripe, tint) = sides(line.tone, cx);
            let (color, text) = line_text(line, lang, cx);
            let body = div()
                .flex_1()
                .min_w_0()
                .pl(space::S3 - size::STRIPE)
                .pr(space::S3)
                .border_l(size::STRIPE)
                .border_color(stripe)
                .when_some(tint, |row, tint| row.bg(tint))
                .text_color(color)
                .child(text);
            h_flex()
                .w_full()
                .items_start()
                .when(numbered && gutter.old, |row| {
                    row.child(line_number(line.old, gutter.width, cx))
                })
                .when(numbered && gutter.new, |row| {
                    row.child(line_number(line.new, gutter.width, cx))
                })
                .child(body)
        }))
}

pub fn lang_of(event: &TraceEvent) -> Option<Lang> {
    match &event.payload {
        TracePayload::FileEdit { path, .. } => Lang::of_path(path),
        TracePayload::Tool { .. } => target_of(event).and_then(Lang::of_path),
        _ => None,
    }
}

struct Painted {
    source: Box<str>,
    shown: SharedString,
    highlights: Rc<[(Range<usize>, HighlightStyle)]>,
}

thread_local! {
    static PAINTED: RefCell<HashMap<u64, Painted>> = RefCell::new(HashMap::new());
}

fn shown(text: &SharedString, highlights: &Rc<[(Range<usize>, HighlightStyle)]>) -> StyledText {
    StyledText::new(text.clone()).with_highlights(highlights.iter().cloned())
}

pub fn painted(
    key: impl Hash,
    source: &str,
    paint: impl FnOnce() -> (SharedString, Spans),
) -> StyledText {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    source.hash(&mut hasher);
    let hash = hasher.finish();
    PAINTED.with_borrow_mut(|cache| {
        if let Some(hit) = cache.get(&hash).filter(|hit| &*hit.source == source) {
            return shown(&hit.shown, &hit.highlights);
        }
        let (text, spans) = paint();
        let highlights: Rc<[(Range<usize>, HighlightStyle)]> = spans
            .into_iter()
            .map(|(range, token)| (range, style(token)))
            .collect();
        if cache.len() >= PAINT_CACHE {
            cache.clear();
        }
        let styled = shown(&text, &highlights);
        cache.insert(
            hash,
            Painted {
                source: source.into(),
                shown: text,
                highlights,
            },
        );
        styled
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_drops_the_old_number_column() {
        let numbers = (1..=24).map(|line| (None, Some(line)));
        let shown = gutter(numbers);
        assert!(!shown.old);
        assert!(shown.new);
    }

    #[test]
    fn the_gutter_is_as_wide_as_the_longest_number() {
        let narrow = gutter([(Some(9), Some(12))]);
        let wide = gutter([(Some(1_204), Some(1_210))]);
        assert_eq!(narrow.width, size::DIGIT * 2. + space::S3);
        assert_eq!(wide.width, size::DIGIT * 4. + space::S3);
    }
}
