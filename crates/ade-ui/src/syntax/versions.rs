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
pub struct Versions {
    old: Open,
    new: Open,
}

impl Versions {
    pub fn enters(&mut self, lang: Lang, version: Version, line: &str) -> Open {
        let before = match version {
            Version::Old => self.old,
            Version::Both | Version::New => self.new,
        };
        if version != Version::New {
            self.old = open_after(lang, self.old, line);
        }
        if version != Version::Old {
            self.new = open_after(lang, self.new, line);
        }
        before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn before_each(lines: &[(Version, &str)]) -> Vec<Open> {
        let mut versions = Versions::default();
        let enter = |(version, line): &(Version, &str)| versions.enters(Lang::Rust, *version, line);
        lines.iter().map(enter).collect()
    }

    #[test]
    fn a_comment_opened_above_reaches_the_lines_below_it() {
        let (nothing, comment) = (Open::Nothing, Open::Comment("*/"));
        let found = before_each(&[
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
        let found = before_each(&[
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
        let found = before_each(&[
            (Version::Old, "/* gone"),
            (Version::Old, "gone too"),
            (Version::New, "kept();"),
            (Version::New, "kept_too();"),
        ]);
        assert_eq!(found, [nothing, comment, nothing, nothing]);
    }
}
