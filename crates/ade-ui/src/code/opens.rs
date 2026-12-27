use std::collections::HashMap;

use ade_git::{DiffLine, LineKind};

use crate::syntax::{Lang, Open, Version, Versions};

type Place = (Option<u32>, Option<u32>);

#[derive(Default)]
pub struct Opens(HashMap<Place, Open>);

impl Opens {
    pub fn of(lang: Option<Lang>, lines: &[DiffLine]) -> Self {
        let Some(lang) = lang else {
            return Self::default();
        };
        let mut versions = Versions::default();
        let mut opens = HashMap::new();
        for line in lines {
            let open = versions.enters(lang, version_of(line.kind), &line.text);
            if open != Open::Nothing {
                opens.insert(place_of(line), open);
            }
        }
        Self(opens)
    }

    pub fn before(&self, line: &DiffLine) -> Open {
        self.0.get(&place_of(line)).copied().unwrap_or_default()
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

    #[test]
    fn every_line_of_an_added_comment_knows_it_is_inside_one() {
        let lines = [
            line(LineKind::Context, Some(1), Some(1), "one();"),
            line(LineKind::Added, None, Some(2), "/* why"),
            line(LineKind::Added, None, Some(3), "it is so"),
            line(LineKind::Added, None, Some(4), "and so */"),
            line(LineKind::Context, Some(2), Some(5), "two();"),
        ];
        let opens = Opens::of(Some(Lang::Rust), &lines);
        let found: Vec<Open> = lines.iter().map(|line| opens.before(line)).collect();
        let (nothing, comment) = (Open::Nothing, Open::Comment("*/"));
        assert_eq!(found, [nothing, nothing, comment, comment, nothing]);
        let plain = Opens::of(None, &lines);
        assert!(lines.iter().all(|line| plain.before(line) == nothing));
    }
}
