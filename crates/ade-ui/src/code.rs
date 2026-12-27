mod opens;
mod rows;
mod text;
mod wrap;

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::timeline::target_of;
use ade_core::{TraceEvent, TracePayload};
use gpui_kit::base::text::CodeBlock;
use gpui_kit::{App, HighlightStyle, Hsla, SharedString};

pub use self::opens::Opens;
pub use self::rows::{
    HunkPlace, Lead, Numbering, Side, code_block, code_column, code_rows, diff_cell, gutter,
    output_block, quiet_line,
};
pub use self::text::CodeText;
use self::text::Highlights;
use crate::look::{ActiveLook as _, Code, Look};
use crate::syntax::{Lang, Lexer, Open, Spans, Token, highlight};

const PAINT_CACHE: usize = 4_096;

const TAB: &str = "    ";
const COMMAND_MARK: &str = "$ ";

pub type Highlighter = dyn Fn(&CodeBlock) -> Vec<(Range<usize>, HighlightStyle)> + Send + Sync;

pub fn text_color(cx: &App) -> Hsla {
    cx.look().code.text
}

pub fn color(token: Token, code: &Code) -> Hsla {
    match token {
        Token::Keyword => code.keyword,
        Token::String => code.string,
        Token::Number | Token::Constant => code.number,
        Token::Function => code.function,
        Token::Type => code.kind,
        Token::Property | Token::Attribute => code.property,
        Token::Tag => code.tag,
        Token::Comment => code.comment,
        Token::Operator | Token::Punctuation => code.operator,
        Token::Added => code.added,
        Token::Removed => code.removed,
    }
}

fn style(token: Token, code: &Code) -> HighlightStyle {
    HighlightStyle {
        color: Some(color(token, code)),
        ..HighlightStyle::default()
    }
}

fn line_spans(lang: Option<Lang>, text: &str) -> Spans {
    spans_after(lang, Open::Nothing, text)
}

fn spans_after(lang: Option<Lang>, open: Open, text: &str) -> Spans {
    lang.map(|lang| Lexer::after(lang, open).line(text))
        .unwrap_or_default()
}

pub fn highlighter(code: Code) -> Arc<Highlighter> {
    Arc::new(move |block: &CodeBlock| {
        block
            .lang()
            .and_then(|lang| Lang::named(&lang))
            .map(|lang| {
                highlight(lang, block.code().as_ref())
                    .into_iter()
                    .map(|(range, token)| (range, style(token, &code)))
                    .collect()
            })
            .unwrap_or_default()
    })
}

pub fn lang_of(event: &TraceEvent) -> Option<Lang> {
    match &event.payload {
        TracePayload::FileEdit { path, .. } => Lang::of_path(path),
        TracePayload::Tool { .. } => target_of(event).and_then(Lang::of_path),
        _ => None,
    }
}

struct Painted {
    whole: Option<Token>,
    source: Box<str>,
    shown: SharedString,
    highlights: Highlights,
}

thread_local! {
    static PAINTED: RefCell<HashMap<u64, Painted>> = RefCell::new(HashMap::new());
}

pub fn drawn_whole_as(source: &str) -> Vec<Option<Token>> {
    PAINTED.with_borrow(|cache| {
        let drawn = cache.values().filter(|drawn| &*drawn.source == source);
        drawn.map(|drawn| drawn.whole).collect()
    })
}

fn whole(spans: &Spans, text: &str) -> Option<Token> {
    match spans.as_slice() {
        [(range, token)] if range.len() == text.len() => Some(*token),
        _ => None,
    }
}

fn painted(
    key: impl Hash,
    source: &str,
    look: &Look,
    paint: impl FnOnce(&str) -> Spans,
) -> CodeText {
    let mut hasher = DefaultHasher::new();
    look.revision.hash(&mut hasher);
    key.hash(&mut hasher);
    source.hash(&mut hasher);
    let hash = hasher.finish();
    PAINTED.with_borrow_mut(|cache| {
        if let Some(hit) = cache.get(&hash).filter(|hit| &*hit.source == source) {
            return CodeText::new(hit.shown.clone(), Rc::clone(&hit.highlights));
        }
        let shown = SharedString::from(source.replace('\t', TAB).replace('\n', " "));
        let spans = paint(&shown);
        let whole = whole(&spans, &shown);
        let highlights: Highlights = spans
            .into_iter()
            .map(|(range, token)| (range, style(token, &look.code)))
            .collect();
        if cache.len() >= PAINT_CACHE {
            cache.clear();
        }
        cache.insert(
            hash,
            Painted {
                whole,
                source: source.into(),
                shown: shown.clone(),
                highlights: Rc::clone(&highlights),
            },
        );
        CodeText::new(shown, highlights)
    })
}

pub fn source_text(source: &str, lang: Option<Lang>, cx: &App) -> CodeText {
    source_text_after(source, lang, Open::Nothing, cx)
}

pub fn source_text_after(source: &str, lang: Option<Lang>, open: Open, cx: &App) -> CodeText {
    painted((lang, open), source, cx.look(), |text| {
        spans_after(lang, open, text)
    })
}

fn quiet_text(source: &str, cx: &App) -> CodeText {
    painted("quiet", source, cx.look(), |text| {
        text.strip_prefix(COMMAND_MARK)
            .map(|command| {
                line_spans(Some(Lang::Shell), command)
                    .into_iter()
                    .map(|(range, token)| {
                        let shift = COMMAND_MARK.len();
                        (range.start + shift..range.end + shift, token)
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}
