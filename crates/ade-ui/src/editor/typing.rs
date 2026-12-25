use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::component::input::language_config::LanguageConfig;
use gpui_kit::component::input::{
    AutoClosingPair, BracketPair, IndentationRules, LanguageProvider, Rope, RopeExt as _,
    SyntaxContext, SyntaxContextProvider, TabSize, set_language_provider,
};
use regex::Regex;

use super::opens::{Opens, first_difference, line};
use crate::syntax::{Lang, Stands, stands};

const LOOKED_AT: usize = 2_000;
const WIDEST: usize = 8;
const WIDE: usize = 4;
const NARROW: usize = 2;
const OPENS_A_BLOCK: &str = r"[\{\(\[:]\s*$";
const CLOSES_A_BLOCK: &str = r"^\s*[\}\)\]]";
const BRACKETS: [Pair; 3] = [('(', ')'), ('[', ']'), ('{', '}')];
const DOUBLE: Pair = ('"', '"');
const SINGLE: Pair = ('\'', '\'');
const BACKTICK: Pair = ('`', '`');

type Pair = (char, char);

pub(super) fn install(cx: &mut App) {
    set_language_provider(Rc::new(Languages::new()), cx);
}

struct Languages {
    own: HashMap<&'static str, Rc<LanguageConfig>>,
    usual: Rc<LanguageConfig>,
}

impl Languages {
    fn new() -> Self {
        let usual = LanguageConfig::default;
        let prose = || usual().brackets([]).auto_closing_pairs([]);
        let script = || closes(&[BRACKETS.as_slice(), &[DOUBLE, SINGLE, BACKTICK]].concat());
        let own = [
            ("text", prose()),
            ("markdown", prose()),
            ("json", json()),
            ("rust", closes(&[BRACKETS.as_slice(), &[DOUBLE]].concat())),
            ("go", script()),
            ("javascript", script()),
            ("typescript", script()),
            ("tsx", script()),
            ("python", opens_after_a_colon()),
            ("yaml", opens_after_a_colon()),
        ];
        let shared = own.map(|(name, config)| (name, Rc::new(config)));
        Self {
            own: shared.into(),
            usual: Rc::new(usual()),
        }
    }
}

impl LanguageProvider for Languages {
    fn config(&self, name: &str) -> Rc<LanguageConfig> {
        Rc::clone(self.own.get(name).unwrap_or(&self.usual))
    }

    fn syntax_context_provider(&self, name: &str) -> Option<Rc<dyn SyntaxContextProvider>> {
        let lang = Lang::named(name)?;
        Some(Rc::new(Reading::new(lang)))
    }
}

fn closes(pairs: &[Pair]) -> LanguageConfig {
    let pair = |(open, close): &Pair| {
        AutoClosingPair::new(open.to_string(), close.to_string())
            .not_in([SyntaxContext::String, SyntaxContext::Comment])
    };
    LanguageConfig::default().auto_closing_pairs(pairs.iter().map(pair))
}

fn json() -> LanguageConfig {
    let [_, square, curly] = BRACKETS;
    let brackets =
        [square, curly].map(|(open, close)| BracketPair::new(open.to_string(), close.to_string()));
    closes(&[square, curly, DOUBLE]).brackets(brackets)
}

fn opens_after_a_colon() -> LanguageConfig {
    let usual = LanguageConfig::default();
    match (Regex::new(OPENS_A_BLOCK), Regex::new(CLOSES_A_BLOCK)) {
        (Ok(opens), Ok(closes)) => usual.indentation_rules(IndentationRules::new(opens, closes)),
        _ => usual,
    }
}

struct Reading {
    lang: Lang,
    known: RefCell<(Rope, Opens)>,
}

impl Reading {
    fn new(lang: Lang) -> Self {
        Self {
            lang,
            known: RefCell::new((Rope::new(), Opens::new(lang))),
        }
    }
}

impl SyntaxContextProvider for Reading {
    fn context_at(&self, text: &Rope, offset: usize) -> SyntaxContext {
        let (known, opens) = &mut *self.known.borrow_mut();
        if let Some(at) = first_difference(known, text) {
            opens.changed_at(text.offset_to_point(at).row);
            *known = text.clone();
        }
        let offset = offset.min(text.len());
        let row = text.offset_to_point(offset).row;
        let at = offset - text.line_start_offset(row);
        let open = opens.before(text, row);
        match stands(self.lang, open, &line(text, row), at) {
            Stands::InCode => SyntaxContext::Code,
            Stands::InText => SyntaxContext::String,
            Stands::InComment => SyntaxContext::Comment,
        }
    }
}

pub(super) fn indent_of(text: &str, language: &str) -> TabSize {
    let mut tabs = 0;
    let mut steps = [0_usize; WIDEST + 1];
    let mut before = 0;
    let lines = text.lines().take(LOOKED_AT);
    for line in lines.filter(|line| !line.trim().is_empty()) {
        if line.starts_with('\t') {
            tabs += 1;
            continue;
        }
        let width = line.len() - line.trim_start_matches(' ').len();
        if let Some(step) = steps.get_mut(width.saturating_sub(before)) {
            *step += 1;
        }
        before = width;
    }
    let found = (NARROW..=WIDEST).max_by_key(|step| (steps[*step], Reverse(*step)));
    match found.filter(|step| steps[*step] > 0) {
        Some(step) if steps[NARROW..].iter().sum::<usize>() >= tabs => TabSize {
            tab_size: step,
            hard_tabs: false,
        },
        _ if tabs > 0 => TabSize {
            tab_size: WIDE,
            hard_tabs: true,
        },
        _ => usual_indent(language),
    }
}

pub(super) fn indent_in(text: &Rope, path: &Path) -> TabSize {
    let last = LOOKED_AT.min(text.lines_len());
    let head = text.slice(0..text.line_start_offset(last)).to_string();
    indent_of(&head, super::langs::of_path(&path.to_string_lossy()))
}

fn usual_indent(language: &str) -> TabSize {
    let is_wide = matches!(
        language,
        "go" | "rust" | "python" | "swift" | "kotlin" | "java" | "c"
    );
    TabSize {
        tab_size: if is_wide { WIDE } else { NARROW },
        hard_tabs: language == "go",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_indent_is_that_of_the_file() {
        let two = "a {\n  b {\n    c\n  }\n}\n";
        let four = "a {\n    b\n    c {\n        d\n    }\n}\n";
        for (text, language, wanted) in [
            (two, "rust", (2, false)),
            (four, "dart", (4, false)),
            ("a {\n\tb {\n\t\tc\n\t}\n}\n", "dart", (4, true)),
            ("a {\n\tb(one,\n\t  two)\n}\n", "go", (4, true)),
            ("/*\n * one\n * two\n */\na {\n  b\n}\n", "css", (2, false)),
            ("", "go", (4, true)),
            ("", "python", (4, false)),
            ("one\ntwo\n", "dart", (2, false)),
        ] {
            let TabSize {
                tab_size,
                hard_tabs,
            } = indent_of(text, language);
            assert_eq!((tab_size, hard_tabs), wanted, "{language}: {text:?}");
        }
    }
}
