use std::ops::Range;

use super::langs::Lang;
use super::lexer::{Lexer, Open, Token};

const LONGEST: usize = 20_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    InCode,
    InText,
    InComment,
}

pub fn open_after(lang: Lang, open: Open, line: &str) -> Open {
    let spec = lang.spec();
    let can_change = match open {
        Open::Nothing => {
            let mut marks = spec.block_comment.iter().chain(spec.long_strings);
            line.len() <= LONGEST && marks.any(|(mark, _)| line.contains(mark))
        }
        Open::Comment(close) | Open::Text(close) => line.contains(close),
    };
    if !can_change {
        return open;
    }
    let mut lexer = Lexer::after(lang, open);
    lexer.line(line);
    lexer.open()
}

pub fn stands(lang: Lang, open: Open, line: &str, at: usize) -> Stands {
    if at == 0 || line.len() > LONGEST {
        return match open {
            Open::Nothing => Stands::InCode,
            Open::Comment(_) => Stands::InComment,
            Open::Text(_) => Stands::InText,
        };
    }
    let mut lexer = Lexer::after(lang, open);
    let spans = lexer.line(line);
    let runs_on = lexer.runs_on() && at == line.len();
    let is_inside =
        |range: &Range<usize>| range.start < at && (at < range.end || runs_on && at == range.end);
    let quotes = lang.spec().quotes;
    match spans.into_iter().find(|(range, _)| is_inside(range)) {
        Some((_, Token::Comment)) => Stands::InComment,
        Some((_, Token::String)) => Stands::InText,
        Some((range, Token::Property)) if line[range.start..].starts_with(quotes) => Stands::InText,
        _ => Stands::InCode,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_the_mark(lang: Lang, open: Open, marked: &str) -> Stands {
        let at = marked.find('|').unwrap();
        stands(lang, open, &marked.replacen('|', "", 1), at)
    }

    #[test]
    fn the_cursor_stands_in_code_in_a_text_or_in_a_comment() {
        use Stands::{InCode, InComment, InText};
        for (lang, marked, wanted) in [
            (Lang::Rust, "|let a = 1;", InCode),
            (Lang::Rust, "let a = |\"word\";", InCode),
            (Lang::Rust, "let a = \"|word\";", InText),
            (Lang::Rust, "let a = \"word|\";", InText),
            (Lang::Rust, "let a = \"word\"|;", InCode),
            (Lang::Rust, "let a = \"word\"|", InCode),
            (Lang::Rust, "let a = \"wor|", InText),
            (Lang::Rust, "let a = \"wor\\\"|", InText),
            (Lang::Rust, "fn a<'|a>() {}", InCode),
            (Lang::Rust, "one(); // two|", InComment),
            (Lang::Rust, "one(); // two */|", InComment),
            (Lang::Rust, "one(); /* two */|", InCode),
            (Lang::Rust, "one(); /* two| */", InComment),
            (Lang::Rust, "one(); /* two|", InComment),
            (Lang::Script, "const a = `wor|", InText),
            (Lang::Json, "{\"na|me\": 1}", InText),
            (Lang::Toml, "na|me = 1", InCode),
            (Lang::Python, "a = 1 # why|", InComment),
            (Lang::Python, "a = \"#|\"", InText),
            (Lang::Markup, "<a href=\"|\">", InText),
            (Lang::Sql, "select 'wor|d' -- why", InText),
            (Lang::Rust, "let \u{43a} = \"\u{441}|\";", InText),
        ] {
            let found = at_the_mark(lang, Open::Nothing, marked);
            assert_eq!(found, wanted, "{marked}");
        }
    }

    #[test]
    fn what_a_line_above_left_open_counts() {
        use Stands::{InCode, InComment, InText};
        for (open, marked, wanted) in [
            (Open::Comment("*/"), "|", InComment),
            (Open::Comment("*/"), "two|", InComment),
            (Open::Comment("*/"), "two */| one();", InCode),
            (Open::Text("`"), "|two`", InText),
            (Open::Text("`"), "two`|", InCode),
        ] {
            let found = at_the_mark(Lang::Script, open, marked);
            assert_eq!(found, wanted, "{open:?} {marked}");
        }
    }

    #[test]
    fn a_line_opens_and_closes_what_the_next_one_begins_with() {
        let (nothing, comment, text) = (Open::Nothing, Open::Comment("*/"), Open::Text("`"));
        for (open, line, wanted) in [
            (nothing, "const a = 1;", nothing),
            (nothing, "one(); /* two", comment),
            (nothing, "one(); /* two */ three();", nothing),
            (nothing, "one(); // /* two", nothing),
            (nothing, "const a = \"/*\";", nothing),
            (nothing, "const a = `two", text),
            (comment, "three /* four", comment),
            (comment, "three */ `four", text),
            (text, "three /* four", text),
            (text, "three` /* four", comment),
        ] {
            assert_eq!(open_after(Lang::Script, open, line), wanted, "{line}");
        }
        assert_eq!(
            open_after(Lang::Python, nothing, "a = \"\"\"two"),
            Open::Text("\"\"\"")
        );
    }
}
