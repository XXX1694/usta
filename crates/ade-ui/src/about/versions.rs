use ade_release::Release;
use ade_words as say;

use crate::news;

type Words = fn() -> &'static str;

#[derive(Clone, Copy)]
pub(super) struct Day(u32, usize);

impl Day {
    pub(super) fn told(self) -> String {
        say::figures::day_in_full(self.1, self.0)
    }
}

pub(super) struct Version {
    tag: &'static str,
    day: Option<Day>,
    lines: &'static [Words],
}

pub(super) struct Shown {
    pub release: Release,
    pub day: Option<Day>,
    pub lines: Vec<&'static str>,
}

const JANUARY: usize = 0;
const DECEMBER: usize = 11;

static OLDEST_FIRST: &[Version] = &[
    Version {
        tag: "0.1.0-beta.12",
        day: Some(Day(23, DECEMBER)),
        lines: &[say::versions::first_agents],
    },
    Version {
        tag: "0.2.0-beta.15",
        day: Some(Day(23, DECEMBER)),
        lines: &[say::versions::first_start, say::versions::demo],
    },
    Version {
        tag: "0.3.0-beta.18",
        day: Some(Day(24, DECEMBER)),
        lines: &[say::versions::commits, say::versions::team],
    },
    Version {
        tag: "0.4.0-beta.25",
        day: Some(Day(24, DECEMBER)),
        lines: &[say::versions::one_question, say::versions::calm],
    },
    Version {
        tag: "0.5.0-beta.27",
        day: Some(Day(24, DECEMBER)),
        lines: &[say::versions::pictures],
    },
    Version {
        tag: "0.5.1-beta.28",
        day: Some(Day(25, DECEMBER)),
        lines: &[say::versions::plain_words, say::versions::text_size],
    },
    Version {
        tag: "0.5.2-beta.29",
        day: Some(Day(25, DECEMBER)),
        lines: &[say::versions::signed],
    },
    Version {
        tag: "0.6.0-beta.30",
        day: Some(Day(25, DECEMBER)),
        lines: &[say::news::first, say::news::looks],
    },
    Version {
        tag: "0.6.1-beta.31",
        day: Some(Day(25, DECEMBER)),
        lines: &[say::versions::russian, say::news::feather],
    },
    Version {
        tag: "0.6.2-beta.32",
        day: Some(Day(25, DECEMBER)),
        lines: &[
            say::news::beside,
            say::versions::own_looks,
            say::versions::change_a_message,
        ],
    },
    Version {
        tag: "0.6.3-beta.33",
        day: Some(Day(25, DECEMBER)),
        lines: &[say::versions::steady_chat],
    },
    Version {
        tag: "0.7.0-beta.34",
        day: Some(Day(26, DECEMBER)),
        lines: &[
            say::news::night,
            say::news::to_merged,
            say::versions::services,
        ],
    },
    Version {
        tag: "0.8.0-beta.35",
        day: Some(Day(26, DECEMBER)),
        lines: &[say::news::code, say::news::conflict, say::news::why],
    },
    Version {
        tag: "0.9.0-beta.36",
        day: Some(Day(26, DECEMBER)),
        lines: &[say::news::ahead, say::news::triage, say::news::before],
    },
    Version {
        tag: "0.10.0-beta.37",
        day: Some(Day(26, DECEMBER)),
        lines: &[
            say::news::phone,
            say::versions::guests,
            say::versions::not_tried,
        ],
    },
    Version {
        tag: "0.11.0-beta.38",
        day: Some(Day(26, DECEMBER)),
        lines: &[
            say::news::line,
            say::versions::asks_you,
            say::versions::nothing_lost,
        ],
    },
    Version {
        tag: "0.12.0-beta.39",
        day: Some(Day(28, DECEMBER)),
        lines: &[
            say::versions::glass,
            say::versions::moves_softly,
            say::versions::several_answers,
        ],
    },
    Version {
        tag: "0.13.0-beta.40",
        day: Some(Day(31, DECEMBER)),
        lines: &[
            say::versions::islands,
            say::versions::by_voice,
            say::versions::by_cable,
        ],
    },
    Version {
        tag: "0.13.1-beta.41",
        day: Some(Day(31, DECEMBER)),
        lines: &[
            say::versions::one_press,
            say::versions::words_as_said,
            say::versions::language_by_ear,
        ],
    },
    Version {
        tag: "0.14.0-beta.42",
        day: Some(Day(1, JANUARY)),
        lines: &[
            say::versions::phone_screens,
            say::versions::night_is_kept,
            say::versions::goes_back,
        ],
    },
    Version {
        tag: "0.15.0-beta.43",
        day: Some(Day(1, JANUARY)),
        lines: &[
            say::versions::servers_as_cards,
            say::versions::commit_says,
            say::versions::only_this_mac,
        ],
    },
];

impl Version {
    fn shown(&self) -> Option<Shown> {
        Some(Shown {
            release: Release::tagged(self.tag)?,
            day: self.day,
            lines: self.lines.iter().map(|line| line()).collect(),
        })
    }
}

pub(super) fn up_to(here: &Release) -> Vec<Shown> {
    let known = OLDEST_FIRST.iter().filter_map(Version::shown);
    let mut shown: Vec<Shown> = known
        .filter(|version| !version.release.is_after(here))
        .collect();
    match shown.last_mut() {
        Some(last) if !here.is_after(&last.release) => last.release = here.clone(),
        _ => shown.push(Shown {
            release: here.clone(),
            day: None,
            lines: news::titles_of(here),
        }),
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(here: &str) -> Vec<String> {
        let here = Release::tagged(here).unwrap();
        let shown = up_to(&here);
        shown.iter().map(|version| version.release.tag()).collect()
    }

    #[test]
    fn the_wing_ends_with_the_version_that_runs() {
        let newest = OLDEST_FIRST.last().unwrap().tag;
        assert_eq!(tags(newest).len(), OLDEST_FIRST.len());
        let (version, build) = newest.rsplit_once('.').unwrap();
        let rebuilt = format!("{version}.{}", build.parse::<u32>().unwrap() + 1);
        assert_eq!(tags(&rebuilt).last().unwrap(), &rebuilt);
        assert_eq!(tags(&rebuilt).len(), OLDEST_FIRST.len());
        let next = tags("99.0.0-beta.999");
        assert_eq!(next.last().unwrap(), "99.0.0-beta.999");
        assert_eq!(next.len(), OLDEST_FIRST.len() + 1);
        assert_eq!(tags("0.3.0-beta.18").len(), 3, "nothing of the future");
    }

    #[test]
    fn each_version_is_newer_than_the_one_before_it() {
        let of = |version: &Version| Release::tagged(version.tag).unwrap();
        for pair in OLDEST_FIRST.windows(2) {
            assert!(of(&pair[1]).is_newer_than(&of(&pair[0])), "{}", pair[1].tag);
            assert!((1..=3).contains(&pair[1].lines.len()));
        }
    }
}
