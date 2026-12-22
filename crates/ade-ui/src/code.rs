mod rows;
mod text;
mod wrap;

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use ade_core::timeline::target_of;
use ade_core::{TraceEvent, TracePayload};
use gpui_kit::base::text::CodeBlock;
use gpui_kit::{HighlightStyle, Hsla, SharedString, rgb};

pub use self::rows::{
    HunkPlace, Numbering, Side, code_block, code_column, code_rows, diff_cell, gutter, quiet_line,
};
pub use self::text::CodeText;
use self::text::Highlights;
use crate::syntax::{Lang, Lexer, Spans, Token, highlight};

const TEXT: u32 = 0xd6d6d6;
const KEYWORD: u32 = 0xb8a9f5;
const STRING: u32 = 0x98d6a0;
const NUMBER: u32 = 0xf0bd85;
const FUNCTION: u32 = 0x86bdf7;
const TYPE: u32 = 0xe6cf85;
const PROPERTY: u32 = 0xeba6c4;
const TAG: u32 = 0xf2a08f;
const COMMENT: u32 = 0x949494;
const OPERATOR: u32 = 0xa6a6a6;
const ADDED: u32 = 0x5cd67a;
const REMOVED: u32 = 0xff7a7a;

const PAINT_CACHE: usize = 4_096;

const TAB: &str = "    ";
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

fn line_spans(lang: Option<Lang>, text: &str) -> Spans {
    lang.map(|lang| Lexer::new(lang).line(text))
        .unwrap_or_default()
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
    highlights: Highlights,
}

thread_local! {
    static PAINTED: RefCell<HashMap<u64, Painted>> = RefCell::new(HashMap::new());
}

fn painted(key: impl Hash, source: &str, paint: impl FnOnce(&str) -> Spans) -> CodeText {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    source.hash(&mut hasher);
    let hash = hasher.finish();
    PAINTED.with_borrow_mut(|cache| {
        if let Some(hit) = cache.get(&hash).filter(|hit| &*hit.source == source) {
            return CodeText::new(hit.shown.clone(), Rc::clone(&hit.highlights));
        }
        let shown = SharedString::from(source.replace('\t', TAB).replace('\n', " "));
        let highlights: Highlights = paint(&shown)
            .into_iter()
            .map(|(range, token)| (range, style(token)))
            .collect();
        if cache.len() >= PAINT_CACHE {
            cache.clear();
        }
        cache.insert(
            hash,
            Painted {
                source: source.into(),
                shown: shown.clone(),
                highlights: Rc::clone(&highlights),
            },
        );
        CodeText::new(shown, highlights)
    })
}

pub fn source_text(source: &str, lang: Option<Lang>) -> CodeText {
    painted(lang, source, |text| line_spans(lang, text))
}

fn quiet_text(source: &str) -> CodeText {
    painted("quiet", source, |text| {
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
