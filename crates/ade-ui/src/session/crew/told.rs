use std::path::Path;

use ade_core::{Standing, Subagent, TimelineItem};
use ade_words::{self as say, Crowd};

use super::super::said::first_words;
use crate::format::without_the_machine;

const MOST_NAMED: usize = 3;
const NAMED_IN_A_CROWD: usize = 2;

pub(super) type Named = (String, Standing);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    Whole,
    Names,
    Counts,
    Short,
    Least,
}

impl Form {
    pub(super) const FROM_THE_WIDEST: [Self; 5] = [
        Self::Whole,
        Self::Names,
        Self::Counts,
        Self::Short,
        Self::Least,
    ];

    fn tells_what_is_over(self) -> bool {
        !matches!(self, Self::Short | Self::Least)
    }

    pub(super) fn names_the_workers(self) -> bool {
        matches!(self, Self::Whole | Self::Names)
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Head {
    pub(super) bright: String,
    pub(super) quiet: String,
    pub(super) failed: Option<String>,
}

impl Head {
    pub(super) fn in_words(&self) -> String {
        let parts = [&self.bright, &self.quiet].into_iter();
        let told = parts.filter(|part| !part.is_empty()).cloned();
        let told = told.collect::<Vec<_>>().join(" ");
        joined([told].into_iter().chain(self.failed.clone()))
    }
}

pub(super) fn word(standing: Standing) -> &'static str {
    match standing {
        Standing::Starts => say::crew::starting(),
        Standing::Works => say::crew::working(),
        Standing::AsksYou => say::crew::asks_you(),
        Standing::Waits => say::crew::waits(),
        Standing::Done => say::crew::is_done(),
        Standing::Failed => say::crew::has_failed(),
        Standing::Stopped => say::crew::was_stopped(),
        Standing::Left => say::crew::no_report(),
    }
}

fn is_at_work(standing: Standing) -> bool {
    matches!(standing, Standing::Starts | Standing::Works)
}

pub(super) fn is_told_brightly(crew: &[Named]) -> impl Fn(Standing) -> bool + use<> {
    let has = |wanted: fn(Standing) -> bool| crew.iter().any(|(_, standing)| wanted(*standing));
    let asks: fn(Standing) -> bool = |standing| standing == Standing::AsksYou;
    let waits: fn(Standing) -> bool = |standing| standing == Standing::Waits;
    let first = [asks, is_at_work, waits].into_iter().find(|it| has(*it));
    move |standing| first.is_none_or(|is_first| is_first(standing))
}

fn crowd(count: usize) -> Crowd {
    match count {
        1 => Crowd::One,
        _ => Crowd::Several,
    }
}

fn verb(standing: Standing, who: Crowd) -> &'static str {
    match standing {
        Standing::Starts | Standing::Works => say::crew::at_work(who),
        Standing::AsksYou => say::crew::needs_you(who),
        Standing::Waits => say::crew::wait(who),
        Standing::Done => say::crew::done(who),
        Standing::Failed => say::crew::failed(who),
        Standing::Stopped | Standing::Left => say::crew::stopped(who),
    }
}

fn listed(names: &[&str]) -> String {
    match names.len() {
        0..=MOST_NAMED => names.join(", "),
        many => {
            let first = names[..NAMED_IN_A_CROWD].join(", ");
            say::roles::and_more(first, many - NAMED_IN_A_CROWD)
        }
    }
}

struct Groups<'a> {
    asks: Vec<&'a str>,
    works: Vec<&'a str>,
    waits: Vec<&'a str>,
    done: usize,
    gone: usize,
    failed: Vec<&'a str>,
    all: usize,
}

impl<'a> Groups<'a> {
    fn of(crew: &'a [Named]) -> Self {
        let named = |wanted: &[Standing]| {
            let own = crew
                .iter()
                .filter(|(_, standing)| wanted.contains(standing));
            own.map(|(name, _)| name.as_str()).collect::<Vec<_>>()
        };
        Self {
            asks: named(&[Standing::AsksYou]),
            works: named(&[Standing::Starts, Standing::Works]),
            waits: named(&[Standing::Waits]),
            done: named(&[Standing::Done]).len(),
            gone: named(&[Standing::Stopped, Standing::Left]).len(),
            failed: named(&[Standing::Failed]),
            all: crew.len(),
        }
    }

    fn over(&self) -> impl Iterator<Item = String> {
        let done = (self.done > 0).then(|| say::team::so_many_done(self.done));
        let gone = (self.gone > 0).then(|| say::team::so_many_stopped(self.gone));
        done.into_iter().chain(gone)
    }

    fn who_failed(&self, form: Form) -> Option<String> {
        let count = self.failed.len();
        match count {
            0 => None,
            _ if form == Form::Least => Some(say::team::so_many_failed(count)),
            1..=NAMED_IN_A_CROWD => {
                let failed = say::crew::failed(crowd(count));
                Some(say::crew::who_does(listed(&self.failed), failed))
            }
            many => Some(say::team::so_many_failed(many)),
        }
    }

    fn at_work(&self, form: Form) -> Option<String> {
        let count = self.works.len();
        match form {
            _ if count == 0 => None,
            _ if form.names_the_workers() => {
                let at_work = say::crew::at_work(crowd(count));
                Some(say::crew::who_does(listed(&self.works), at_work))
            }
            _ => Some(say::team::at_work(count)),
        }
    }

    fn waiting(&self) -> Option<String> {
        let count = self.waits.len();
        (count > 0).then(|| say::team::so_many_wait(count))
    }
}

fn joined(parts: impl IntoIterator<Item = String>) -> String {
    parts.into_iter().collect::<Vec<_>>().join(", ")
}

pub(super) fn head(crew: &[Named], form: Form) -> Head {
    let groups = Groups::of(crew);
    let failed = groups.who_failed(form);
    let has_room = form.tells_what_is_over();
    let aside = || {
        let over = groups.over().filter(move |_| has_room);
        over.chain(groups.waiting().filter(|_| form == Form::Whole))
    };
    let whose = |names: &[&str]| match form.names_the_workers() {
        true => listed(names),
        false => say::crew::agents(names.len()),
    };
    let (asks, works, waits) = (&groups.asks, &groups.works, &groups.waits);
    let (bright, quiet) = if !asks.is_empty() {
        let needs_you = say::crew::needs_you(crowd(asks.len())).to_owned();
        let rest = joined(groups.at_work(form).into_iter().chain(aside()));
        let quiet = match rest.is_empty() {
            true => needs_you,
            false => say::crew::and_then(needs_you, rest),
        };
        (listed(asks), quiet)
    } else if form == Form::Least && !works.is_empty() {
        (say::team::at_work(works.len()), String::new())
    } else if form == Form::Least && !waits.is_empty() {
        (say::team::so_many_wait(waits.len()), String::new())
    } else if !works.is_empty() {
        let at_work = say::crew::at_work(crowd(works.len())).to_owned();
        let quiet = joined(std::iter::once(at_work).chain(aside()));
        (whose(works), quiet)
    } else if !waits.is_empty() {
        let wait = say::crew::wait(crowd(waits.len())).to_owned();
        let over = groups.over().filter(|_| has_room);
        (whose(waits), joined(std::iter::once(wait).chain(over)))
    } else if groups.done == groups.all {
        let done = say::crew::done(crowd(groups.all)).to_owned();
        (say::crew::agents(groups.all), done)
    } else {
        (say::crew::agents(groups.all), joined(groups.over()))
    };
    Head {
        bright,
        quiet,
        failed,
    }
}

pub(super) fn spoken(crew: &[Named]) -> String {
    let each = crew
        .iter()
        .map(|(name, standing)| say::crew::who_does(name, verb(*standing, Crowd::One)));
    each.collect::<Vec<_>>().join(", ")
}

fn why(member: &Subagent) -> Option<String> {
    member.items().iter().rev().find_map(|item| match item {
        TimelineItem::Error(event) => Some(event.said()),
        _ => None,
    })
}

pub(super) fn beside(member: &Subagent, standing: Standing, root: &Path) -> String {
    let report = || {
        let told = member.report().map(|(_, text)| first_words(text));
        told.map(|told| without_the_machine(&told, root))
    };
    match standing {
        Standing::Done => report().unwrap_or_else(|| say::crew::is_done().to_owned()),
        Standing::Failed => report()
            .or_else(|| why(member))
            .unwrap_or_else(|| say::crew::no_reason().to_owned()),
        Standing::Stopped => say::crew::was_stopped().to_owned(),
        Standing::Left => say::crew::no_report().to_owned(),
        _ => member.task().unwrap_or(member.kind()).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, here};

    use super::*;

    fn crew(standings: &[(&str, Standing)]) -> Vec<Named> {
        let named = standings.iter();
        named
            .map(|(name, standing)| ((*name).to_owned(), *standing))
            .collect()
    }

    fn whole(standings: &[(&str, Standing)], form: Form) -> String {
        let Head {
            bright,
            quiet,
            failed,
        } = head(&crew(standings), form);
        let parts = [Some(bright), Some(quiet), failed].into_iter().flatten();
        parts
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" | ")
    }

    #[test]
    fn whoever_works_is_named_and_the_word_never_goes() {
        use Standing::*;
        let three = [
            ("Builder 1", Works),
            ("Builder 2", Starts),
            ("Reviewer", Works),
        ];
        let one_done = [("Builder 1", Works), ("Builder 2", Works), ("Tester", Done)];
        let asks = [
            ("Builder 1", Done),
            ("Builder 2", AsksYou),
            ("Builder 3", Works),
            ("Tester", Works),
        ];
        let mut many: Vec<(&str, Standing)> = vec![("Builder 1", Works), ("Builder 2", Works)];
        many.extend([("Explorer", Works); 5]);
        many.extend([("Tester", Done); 3]);
        let failed = [("Builder 1", Works), ("Tester", Failed)];
        for (crew, english, russian) in [
            (
                &three[..],
                "Builder 1, Builder 2, Reviewer | at work",
                "Builder 1, Builder 2, Reviewer | работают",
            ),
            (
                &one_done,
                "Builder 1, Builder 2 | at work, 1 done",
                "Builder 1, Builder 2 | работают, 1 закончил",
            ),
            (
                &asks,
                "Builder 2 | needs you. Builder 3, Tester at work, 1 done",
                "Builder 2 | ждёт вас. Builder 3, Tester работают, 1 закончил",
            ),
            (
                &many,
                "Builder 1, Builder 2 and 5 more | at work, 3 done",
                "Builder 1, Builder 2 и ещё 5 | работают, 3 закончили",
            ),
            (
                &failed,
                "Builder 1 | at work | Tester failed",
                "Builder 1 | работает | Tester не справился",
            ),
        ] {
            for (tongue, wanted) in [(Tongue::English, english), (Tongue::Russian, russian)] {
                let _here = here(tongue);
                assert_eq!(whole(crew, Form::Whole), wanted);
            }
        }
    }

    #[test]
    fn what_is_over_is_told_by_its_end() {
        use Standing::*;
        let done = [("Builder", Done), ("Tester", Done), ("Reviewer", Done)];
        assert_eq!(whole(&done, Form::Whole), "3 agents | done");
        let _here = here(Tongue::Russian);
        assert_eq!(whole(&done, Form::Whole), "3 агента | закончили");
        drop(_here);
        let mixed = [("Builder", Done), ("Tester", Failed), ("Reviewer", Stopped)];
        assert_eq!(
            whole(&mixed, Form::Whole),
            "3 agents | 1 done, 1 stopped | Tester failed"
        );
        let waits = [("Planner", Waits), ("Tester", Done)];
        assert_eq!(
            whole(&waits, Form::Whole),
            "Planner | waits for other agents, 1 done"
        );
    }

    #[test]
    fn a_narrow_line_counts_before_it_leaves_anybody_out() {
        use Standing::*;
        let crew = [("Builder 1", Works), ("Builder 2", Works), ("Tester", Done)];
        assert_eq!(whole(&crew, Form::Counts), "2 agents | at work, 1 done");
        assert_eq!(whole(&crew, Form::Short), "2 agents | at work");
        assert_eq!(whole(&crew, Form::Least), "2 at work");
        let failed = [("Builder 1", Works), ("Tester", Failed)];
        assert_eq!(whole(&failed, Form::Least), "1 at work | 1 failed");
        let _here = here(Tongue::Russian);
        assert_eq!(whole(&failed, Form::Least), "1 работает | 1 не справился");
        drop(_here);
        let asks = [
            ("Builder 2", AsksYou),
            ("Builder 3", Works),
            ("Tester", Works),
        ];
        for form in [Form::Counts, Form::Least] {
            assert_eq!(whole(&asks, form), "Builder 2 | needs you. 2 at work");
        }
    }

    #[test]
    fn who_waits_for_others_is_the_first_to_be_left_out() {
        use Standing::*;
        let crew = [
            ("Planner", Waits),
            ("Builder", Works),
            ("Tester", Done),
            ("Writer", Failed),
        ];
        let told = |form| whole(&crew, form);
        assert_eq!(
            told(Form::Whole),
            "Builder | at work, 1 done, 1 waits for others | Writer failed"
        );
        assert_eq!(
            told(Form::Names),
            "Builder | at work, 1 done | Writer failed"
        );
        let _here = here(Tongue::Russian);
        assert_eq!(
            told(Form::Whole),
            "Builder | работает, 1 закончил, 1 ждёт других | Writer не справился"
        );
    }

    #[test]
    fn the_signs_are_of_those_the_bright_words_name() {
        use Standing::*;
        for (standings, bright) in [
            (&[Done, AsksYou, Works, Waits][..], &[AsksYou][..]),
            (&[Done, Works, Starts, Waits], &[Works, Starts]),
            (&[Done, Waits, Failed], &[Waits]),
            (&[Done, Done], &[Done, Done]),
            (&[Done, Failed], &[Done, Failed]),
        ] {
            let crew: Vec<(&str, Standing)> = standings.iter().map(|it| ("Agent", *it)).collect();
            let is_bright = is_told_brightly(&self::crew(&crew));
            let shown: Vec<Standing> = standings
                .iter()
                .copied()
                .filter(|it| is_bright(*it))
                .collect();
            assert_eq!(shown, bright, "{standings:?}");
        }
    }

    #[test]
    fn a_reader_of_the_screen_hears_everybody() {
        use Standing::*;
        let mut crowd = vec![("Explorer", Works); 6];
        crowd.push(("Tester", AsksYou));
        let told = spoken(&self::crew(&crowd));
        assert_eq!(told.matches("at work").count(), 6);
        assert!(told.ends_with("Tester needs you"), "{told}");
    }
}
