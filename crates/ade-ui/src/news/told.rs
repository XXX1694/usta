use std::sync::LazyLock;

use ade_release::Release;
use ade_words as say;

use super::clip::Clip;

pub(super) const MOST: usize = 3;

pub(super) struct Piece {
    pub name: &'static str,
    pub since: &'static str,
    pub title: fn() -> &'static str,
    pub line: fn() -> &'static str,
    pub clip: Option<Clip>,
}

fn piece(
    name: &'static str,
    since: &'static str,
    title: fn() -> &'static str,
    line: fn() -> &'static str,
    clip: &str,
) -> Piece {
    Piece {
        name,
        since,
        title,
        line,
        clip: Clip::read(clip),
    }
}

pub(super) static NEWEST_FIRST: LazyLock<Vec<Piece>> = LazyLock::new(|| {
    vec![
        piece(
            "line",
            "0.11.0",
            say::news::line,
            say::news::line_line,
            include_str!("clips/line.json"),
        ),
        piece(
            "phone",
            "0.10.0",
            say::news::phone,
            say::news::phone_line,
            include_str!("clips/phone.json"),
        ),
        piece(
            "variants",
            "0.10.0",
            say::news::variants,
            say::news::variants_line,
            include_str!("clips/variants.json"),
        ),
        piece(
            "schedule",
            "0.10.0",
            say::news::schedule,
            say::news::schedule_line,
            include_str!("clips/schedule.json"),
        ),
        piece(
            "ahead",
            "0.9.0",
            say::news::ahead,
            say::news::ahead_line,
            include_str!("clips/ahead.json"),
        ),
        piece(
            "triage",
            "0.9.0",
            say::news::triage,
            say::news::triage_line,
            include_str!("clips/triage.json"),
        ),
        piece(
            "before",
            "0.9.0",
            say::news::before,
            say::news::before_line,
            include_str!("clips/before.json"),
        ),
        piece(
            "code",
            "0.8.0",
            say::news::code,
            say::news::code_line,
            include_str!("clips/code.json"),
        ),
        piece(
            "conflict",
            "0.8.0",
            say::news::conflict,
            say::news::conflict_line,
            include_str!("clips/conflict.json"),
        ),
        piece(
            "why",
            "0.8.0",
            say::news::why,
            say::news::why_line,
            include_str!("clips/why.json"),
        ),
        piece(
            "night",
            "0.7.0",
            say::news::night,
            say::news::night_line,
            include_str!("clips/night.json"),
        ),
        piece(
            "merged",
            "0.7.0",
            say::news::to_merged,
            say::news::to_merged_line,
            include_str!("clips/merged.json"),
        ),
        piece(
            "bar",
            "0.7.0",
            say::news::bar,
            say::news::bar_line,
            include_str!("clips/bar.json"),
        ),
        piece(
            "beside",
            "0.6.2",
            say::news::beside,
            say::news::beside_line,
            include_str!("clips/beside.json"),
        ),
        piece(
            "feather",
            "0.6.1",
            say::news::feather,
            say::news::feather_line,
            include_str!("clips/feather.json"),
        ),
        piece(
            "first",
            "0.6.0",
            say::news::first,
            say::news::first_line,
            include_str!("clips/first.json"),
        ),
        piece(
            "looks",
            "0.6.0",
            say::news::looks,
            say::news::looks_line,
            include_str!("clips/looks.json"),
        ),
    ]
});

pub(super) fn between(seen: &Release, here: &Release) -> Vec<&'static Piece> {
    let is_new = |piece: &&Piece| {
        let since = Release::tagged(piece.since);
        since.is_some_and(|since| since.is_after(seen) && !since.is_after(here))
    };
    NEWEST_FIRST.iter().filter(is_new).collect()
}

pub(super) fn titles_of(here: &Release) -> Vec<&'static str> {
    let is_own = |piece: &&Piece| {
        let since = Release::tagged(piece.since);
        since.is_some_and(|since| !since.is_after(here) && !here.is_after(&since))
    };
    let own = NEWEST_FIRST.iter().filter(is_own);
    own.map(|piece| (piece.title)()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TITLE: usize = 26;
    const LINE: usize = 34;

    fn count(seen: &str, here: &str) -> usize {
        let of = |tag: &str| Release::tagged(tag).unwrap();
        between(&of(seen), &of(here)).len()
    }

    #[test]
    fn only_what_came_since_is_new() {
        assert_eq!(count("v0.5.2-beta.29", "v0.6.0-beta.30"), 2);
        assert_eq!(count("v0.5.2-beta.29", "v0.6.1-beta.31"), 3);
        assert_eq!(count("v0.6.0-beta.30", "v0.6.1-beta.31"), 1);
        assert_eq!(count("v0.6.1-beta.31", "v0.6.1-beta.32"), 0);
        assert_eq!(count("v0.6.1-beta.31", "v0.6.0-beta.30"), 0);
        assert_eq!(count("v0.6.1-beta.31", "v0.6.2-beta.32"), 1);
        assert_eq!(count("v0.6.3-beta.33", "v0.7.0-beta.34"), 3);
        assert_eq!(count("v0.7.0-beta.34", "v0.7.0-beta.35"), 0);
        assert_eq!(count("v0.7.0-beta.34", "v0.8.0-beta.35"), 3);
        assert_eq!(count("v0.8.0-beta.35", "v0.9.0-beta.36"), 3);
        assert_eq!(count("v0.9.0-beta.36", "v0.10.0-beta.37"), 3);
        assert_eq!(count("v0.10.0-beta.37", "v0.11.0-beta.38"), 1);
    }

    #[test]
    fn one_version_fits_into_the_window_and_many_leave_nothing_out() {
        let of = |piece: &Piece| Release::tagged(piece.since).unwrap();
        for piece in NEWEST_FIRST.iter() {
            let own = NEWEST_FIRST.iter().filter(|it| it.since == piece.since);
            assert!(own.count() <= MOST, "{}", piece.since);
        }
        let versions: Vec<Release> = NEWEST_FIRST.iter().map(of).collect();
        let newest_first = versions.windows(2).all(|two| !two[1].is_after(&two[0]));
        assert!(newest_first, "the first three are the newest");
        assert_eq!(
            count("v0.5.2-beta.29", "v0.11.0-beta.38"),
            NEWEST_FIRST.len()
        );
    }

    #[test]
    fn every_piece_has_its_clip_and_words_that_fit() {
        for piece in NEWEST_FIRST.iter() {
            assert!(piece.clip.is_some(), "{}", (piece.title)());
            for tongue in say::Tongue::ALL {
                let said = |words: fn() -> &'static str| say::said_in(tongue, words);
                let (title, line) = (said(piece.title), said(piece.line));
                assert!(title.chars().count() <= TITLE, "{title}");
                assert!(line.chars().count() <= LINE, "{line}");
            }
        }
    }
}
