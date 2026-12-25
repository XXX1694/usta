use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::component::input::{
    EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter,
    InputHighlighterFactory, Rope, RopeExt as _,
};
use gpui_kit::{Context, HighlightStyle, SharedString, Window};

use super::indents;
use super::opens::{Opens, line};
use crate::syntax::{Lang, Lexer, Token};

const LONGEST: usize = 20_000;

type Runs = Vec<(Range<usize>, HighlightStyle)>;

pub(super) fn factory() -> InputHighlighterFactory {
    Rc::new(|name| {
        let lexed = Lexed::new(name.to_owned().into(), Lang::named(name)?);
        Some(Box::new(lexed) as Box<dyn InputHighlighter>)
    })
}

struct Lexed {
    name: SharedString,
    lang: Lang,
    text: Rope,
    opens: RefCell<Opens>,
}

impl Lexed {
    fn new(name: SharedString, lang: Lang) -> Self {
        Self {
            name,
            lang,
            text: Rope::new(),
            opens: RefCell::new(Opens::new(lang)),
        }
    }

    fn read(&mut self, text: &Rope, changed_at: usize) {
        self.text = text.clone();
        let row = text.offset_to_point(changed_at).row;
        self.opens.get_mut().changed_at(row);
    }

    fn painted(&self, range: &Range<usize>, resolver: &dyn HighlightStyleResolver) -> Runs {
        let first = self.text.offset_to_point(range.start).row;
        let last = self.text.offset_to_point(range.end).row;
        let open = self.opens.borrow_mut().before(&self.text, first);
        let mut lexer = Lexer::after(self.lang, open);
        let mut runs = Runs::new();
        for row in first..=last {
            let line = line(&self.text, row);
            if line.len() > LONGEST {
                continue;
            }
            let start = self.text.line_start_offset(row);
            for (span, token) in lexer.line(&line) {
                let from = (start + span.start).max(range.start);
                let to = (start + span.end).min(range.end);
                if let Some(style) = resolver.style(name_of(token)).filter(|_| from < to) {
                    runs.push((from..to, style));
                }
            }
        }
        runs
    }
}

impl InputHighlighter for Lexed {
    fn language(&self) -> SharedString {
        self.name.clone()
    }

    fn update(
        &mut self,
        edit: Option<InputEdit>,
        text: &Rope,
        _: bool,
        _: &mut Window,
        _: &mut Context<EditorState>,
    ) {
        self.read(text, edit.map_or(0, |edit| edit.start_byte));
    }

    fn styles(&self, range: &Range<usize>, resolver: &dyn HighlightStyleResolver) -> Runs {
        let mut whole = Runs::new();
        let mut at = range.start;
        for (run, style) in self.painted(range, resolver) {
            if at < run.start {
                whole.push((at..run.start, HighlightStyle::default()));
            }
            at = run.end;
            whole.push((run, style));
        }
        if at < range.end {
            whole.push((at..range.end, HighlightStyle::default()));
        }
        whole
    }

    fn fold_ranges(&self, text: &Rope) -> Vec<FoldRange> {
        indents::folds(&text.to_string())
    }
}

fn name_of(token: Token) -> &'static str {
    match token {
        Token::Keyword => "keyword",
        Token::Constant => "constant",
        Token::String => "string",
        Token::Number => "number",
        Token::Comment => "comment",
        Token::Function => "function",
        Token::Type => "type",
        Token::Property => "property",
        Token::Attribute => "attribute",
        Token::Tag => "tag",
        Token::Operator => "operator",
        Token::Punctuation => "punctuation",
        Token::Added | Token::Removed => "variable",
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::ActiveTheme as _;
    use gpui_kit::{App, TestAppContext};

    use super::*;
    use crate::look::{ActiveLook as _, hex};

    const TEXT: &str = "-- why\nselect name /* two\nlines */ from trips where id = 'word';\n";

    fn styles(lexed: &Lexed, range: Range<usize>, cx: &App) -> Runs {
        lexed.styles(&range, &*cx.theme().highlight_theme)
    }

    #[gpui_kit::test]
    fn a_language_without_a_grammar_is_painted_by_the_lexer(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::theme::apply(cx, false);
            let code = cx.look().code;
            let mut lexed = Lexed::new("sql".into(), Lang::Sql);
            lexed.read(&Rope::from_str(TEXT), 0);
            for (word, role) in [
                ("why", code.comment),
                ("select", code.keyword),
                ("two", code.comment),
                ("lines", code.comment),
                ("from", code.keyword),
                ("word", code.string),
            ] {
                let at = TEXT.find(word).unwrap();
                let runs = styles(&lexed, at..at + word.len(), cx);
                let colours: Vec<_> = runs.iter().map(|(_, style)| style.color.map(hex)).collect();
                assert_eq!(colours, [Some(hex(role))], "{word}");
            }
            lexed.read(&Rope::from_str(&TEXT.replace("/* two", "")), 19);
            let at = TEXT.replace("/* two", "").find("lines").unwrap();
            let runs = styles(&lexed, at..at + 5, cx);
            assert_eq!(runs[0].1.color, None, "the comment is not open any more");
        });
    }

    #[gpui_kit::test]
    fn the_runs_cover_what_was_asked_without_a_gap(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::theme::apply(cx, false);
            let mut lexed = Lexed::new("sql".into(), Lang::Sql);
            lexed.read(&Rope::from_str(TEXT), 0);
            for from in 0..TEXT.len() {
                for to in from + 1..=TEXT.len() {
                    let mut at = from;
                    for (run, _) in styles(&lexed, from..to, cx) {
                        assert_eq!(run.start, at, "{from}..{to}");
                        assert!(run.end > at, "{from}..{to}");
                        at = run.end;
                    }
                    assert_eq!(at, to, "{from}..{to}");
                }
            }
        });
    }
}
