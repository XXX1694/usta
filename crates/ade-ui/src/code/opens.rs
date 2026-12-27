use std::collections::HashMap;

use ade_git::{DiffLine, Hunk, LineKind};

use crate::syntax::{Before, Lang, Open, Version, Versions};

type Place = (Option<u32>, Option<u32>);

#[derive(Default)]
pub struct Opens(HashMap<Place, Before>);

impl Opens {
    pub fn of(lang: Option<Lang>, hunk: &Hunk, shown: usize) -> Self {
        let Some(lang) = lang else {
            return Self::default();
        };
        let mut versions = Versions::from_the_top(hunk.old_start <= 1, hunk.new_start <= 1);
        let mut opens = HashMap::new();
        for line in hunk.lines.iter().take(shown) {
            let before = versions.enters(lang, version_of(line.kind), &line.text);
            if !before.is_plain() {
                opens.insert(place_of(line), before);
            }
        }
        Self(opens)
    }

    pub fn before(&self, line: &DiffLine) -> Open {
        let before = self.0.get(&place_of(line)).copied().unwrap_or_default();
        match line.kind {
            LineKind::Removed => before.old,
            LineKind::Context | LineKind::Added => before.new,
        }
    }

    pub fn before_in_the_old(&self, line: &DiffLine) -> Open {
        let before = self.0.get(&place_of(line)).copied().unwrap_or_default();
        match line.kind {
            LineKind::Added => before.new,
            LineKind::Context | LineKind::Removed => before.old,
        }
    }
}

fn place_of(line: &DiffLine) -> Place {
    (line.old_line, line.new_line)
}

fn version_of(kind: LineKind) -> Version {
    match kind {
        LineKind::Context => Version::Both,
        LineKind::Removed => Version::Old,
        LineKind::Added => Version::New,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(kind: LineKind, old: Option<u32>, new: Option<u32>, text: &str) -> DiffLine {
        DiffLine {
            kind,
            old_line: old,
            new_line: new,
            text: text.to_owned(),
            missing_newline: false,
        }
    }

    fn hunk(lines: Vec<DiffLine>) -> Hunk {
        Hunk {
            old_start: 7,
            old_len: 2,
            new_start: 7,
            new_len: 5,
            section: None,
            lines,
        }
    }

    #[test]
    fn every_line_of_an_added_comment_knows_it_is_inside_one() {
        let hunk = hunk(vec![
            line(LineKind::Context, Some(7), Some(7), "one();"),
            line(LineKind::Added, None, Some(8), "/* why"),
            line(LineKind::Added, None, Some(9), "it is so"),
            line(LineKind::Added, None, Some(10), "and so */"),
            line(LineKind::Context, Some(8), Some(11), "two();"),
        ]);
        let (nothing, comment) = (Open::Nothing, Open::Comment("*/"));
        let all = Opens::of(Some(Lang::Rust), &hunk, hunk.lines.len());
        let found: Vec<Open> = hunk.lines.iter().map(|line| all.before(line)).collect();
        assert_eq!(found, [nothing, nothing, comment, comment, nothing]);
        let plain = Opens::of(None, &hunk, hunk.lines.len());
        assert!(hunk.lines.iter().all(|line| plain.before(line) == nothing));
        let two = Opens::of(Some(Lang::Rust), &hunk, 2);
        assert_eq!(two.0.len(), 0);
    }

    #[test]
    fn beside_a_new_comment_the_old_text_of_a_shared_line_stays_code() {
        let hunk = hunk(vec![
            line(LineKind::Added, None, Some(7), "/*"),
            line(LineKind::Context, Some(7), Some(8), "code();"),
            line(LineKind::Added, None, Some(9), "*/"),
        ]);
        let opens = Opens::of(Some(Lang::Rust), &hunk, 3);
        let shared = &hunk.lines[1];
        assert_eq!(opens.before(shared), Open::Comment("*/"));
        assert_eq!(opens.before_in_the_old(shared), Open::Nothing);
    }

    #[gpui_kit::test]
    fn the_rows_of_a_card_draw_a_comment_of_many_lines_as_one(cx: &mut gpui_kit::TestAppContext) {
        use crate::detail::{DetailLine, LineTone};
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::theme::apply(cx, false);
            let lines = ["+/* why it is", "+so in a card", "+*/", " code();"].map(|text| {
                let tone = match text.starts_with('+') {
                    true => LineTone::Added,
                    false => LineTone::Plain,
                };
                DetailLine::new(text, tone)
            });
            let mut lines = lines.to_vec();
            lines.push(DetailLine::new("@@ edit 2 of 2", LineTone::Quiet));
            lines.push(DetailLine::new("+/* opened in the first", LineTone::Added));
            lines.push(DetailLine::new("@@ edit 2 of 2", LineTone::Quiet));
            lines.push(DetailLine::new("+after_the_break();", LineTone::Added));
            lines.push(DetailLine::new("@@ -0,0 +1,3 @@", LineTone::Quiet));
            lines.push(DetailLine::new("+\"\"\"", LineTone::Added));
            lines.push(DetailLine::new("+text of a new file", LineTone::Added));
            crate::code::code_rows(&lines, Some(Lang::Rust), cx);
            let whole = crate::code::drawn_whole_as("so in a card");
            assert_eq!(whole, [Some(crate::syntax::Token::Comment)]);
            assert_eq!(crate::code::drawn_whole_as("code();"), [None]);
            assert_eq!(crate::code::drawn_whole_as("after_the_break();"), [None]);
            crate::code::code_rows(&lines, Some(Lang::Python), cx);
            let text = crate::code::drawn_whole_as("text of a new file");
            assert!(
                text.contains(&Some(crate::syntax::Token::String)),
                "{text:?}"
            );
        });
    }
}
