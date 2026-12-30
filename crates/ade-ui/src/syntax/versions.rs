use super::langs::Lang;
use super::lexer::Open;
use super::stands::open_after;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    Both,
    Old,
    New,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Before {
    pub old: Open,
    pub new: Open,
}

impl Before {
    pub fn is_plain(self) -> bool {
        self == Self::default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Versions {
    before: Before,
    old: Sight,
    new: Sight,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Sight {
    FromTheTop,
    #[default]
    FromSomewhere,
    Lost,
}

impl Sight {
    fn of(from_the_top: bool) -> Self {
        match from_the_top {
            true => Self::FromTheTop,
            false => Self::FromSomewhere,
        }
    }

    fn after(&mut self, lang: Lang, open: Open, line: &str) -> Open {
        if *self == Self::Lost {
            return Open::Nothing;
        }
        match open_after(lang, open, line) {
            Open::Text(close) if *self != Self::FromTheTop && closes_as_it_opens(lang, close) => {
                *self = Self::Lost;
                Open::Nothing
            }
            sure => sure,
        }
    }
}

fn closes_as_it_opens(lang: Lang, close: &str) -> bool {
    let mut texts = lang.spec().long_strings.iter();
    texts.any(|(opens, closes)| opens == closes && *closes == close)
}

impl Versions {
    pub fn from_the_top(old: bool, new: bool) -> Self {
        Self {
            before: Before::default(),
            old: Sight::of(old),
            new: Sight::of(new),
        }
    }

    pub fn enters(&mut self, lang: Lang, version: Version, line: &str) -> Before {
        let before = match version {
            Version::Both => self.before,
            Version::Old => Before {
                new: self.before.old,
                ..self.before
            },
            Version::New => Before {
                old: self.before.new,
                ..self.before
            },
        };
        if version != Version::New {
            self.before.old = self.old.after(lang, self.before.old, line);
        }
        if version != Version::Old {
            self.before.new = self.new.after(lang, self.before.new, line);
        }
        before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn before_each(lang: Lang, mut versions: Versions, lines: &[(Version, &str)]) -> Vec<Open> {
        let enter = |(version, line): &(Version, &str)| {
            let before = versions.enters(lang, *version, line);
            match version {
                Version::Old => before.old,
                Version::Both | Version::New => before.new,
            }
        };
        lines.iter().map(enter).collect()
    }

    fn in_rust(lines: &[(Version, &str)]) -> Vec<Open> {
        before_each(Lang::Rust, Versions::default(), lines)
    }

    #[test]
    fn a_comment_opened_above_reaches_the_lines_below_it() {
        let (nothing, comment) = (Open::Nothing, Open::Comment("*/"));
        let found = in_rust(&[
            (Version::Both, "one(); /* why"),
            (Version::Both, "it is so"),
            (Version::Both, "and so */ two();"),
            (Version::Both, "three();"),
        ]);
        assert_eq!(found, [nothing, comment, comment, nothing]);
    }

    #[test]
    fn the_old_and_the_new_version_are_read_apart() {
        let (nothing, comment) = (Open::Nothing, Open::Comment("*/"));
        let found = in_rust(&[
            (Version::Old, "one();"),
            (Version::New, "/* one();"),
            (Version::Old, "two();"),
            (Version::New, "two();"),
            (Version::Old, "three();"),
            (Version::New, "three(); */"),
            (Version::Both, "four();"),
        ]);
        assert_eq!(
            found,
            [
                nothing, nothing, nothing, comment, nothing, comment, nothing
            ]
        );
    }

    #[test]
    fn a_removed_opening_leaves_the_new_version_in_code() {
        let (nothing, comment) = (Open::Nothing, Open::Comment("*/"));
        let found = in_rust(&[
            (Version::Old, "/* gone"),
            (Version::Old, "gone too"),
            (Version::New, "kept();"),
            (Version::New, "kept_too();"),
        ]);
        assert_eq!(found, [nothing, comment, nothing, nothing]);
    }

    #[test]
    fn a_line_both_have_stands_in_each_version_where_that_version_is() {
        let mut versions = Versions::default();
        versions.enters(Lang::Rust, Version::New, "/*");
        let shared = versions.enters(Lang::Rust, Version::Both, "code();");
        assert_eq!(
            (shared.old, shared.new),
            (Open::Nothing, Open::Comment("*/"))
        );
    }

    #[test]
    fn the_end_of_a_text_above_the_hunk_does_not_open_one_below() {
        let lines = [
            (Version::Both, "    Returns the total."),
            (Version::Both, "    \"\"\""),
            (Version::Old, "    return a"),
            (Version::New, "    return a + b"),
        ];
        let found = before_each(Lang::Python, Versions::default(), &lines);
        assert_eq!(found, [Open::Nothing; 4]);
        let script = [
            (Version::Both, "  where id = 1`;"),
            (Version::Both, "run();"),
        ];
        let found = before_each(Lang::Script, Versions::default(), &script);
        assert_eq!(found, [Open::Nothing; 2]);
    }

    #[test]
    fn a_text_of_many_lines_is_followed_when_the_file_is_read_from_its_top() {
        let text = Open::Text("\"\"\"");
        let lines = [
            (Version::New, "\"\"\""),
            (Version::New, "Returns the total."),
            (Version::New, "\"\"\""),
            (Version::New, "total = a + b"),
        ];
        let found = before_each(Lang::Python, Versions::from_the_top(true, true), &lines);
        assert_eq!(found, [Open::Nothing, text, text, Open::Nothing]);
    }

    #[test]
    fn after_a_text_whose_side_is_unsure_the_rest_of_the_hunk_is_read_line_by_line() {
        let lines = [
            (Version::Both, "usage := `"),
            (Version::Both, "  cp dist/* out"),
            (Version::Both, "`"),
            (Version::Both, "run()"),
        ];
        let found = before_each(Lang::Go, Versions::default(), &lines);
        assert_eq!(found, [Open::Nothing; 4]);
    }
}
