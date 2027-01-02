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
    Asking,
    Unnamed,
}

impl Form {
    pub(super) const FROM_THE_WIDEST: [Self; 7] = [
        Self::Whole,
        Self::Names,
        Self::Counts,
        Self::Short,
        Self::Least,
        Self::Asking,
        Self::Unnamed,
    ];

    fn tells_what_is_over(self) -> bool {
        !matches!(self, Self::Short) && !self.is_least()
    }

    fn is_least(self) -> bool {
        matches!(self, Self::Least | Self::Asking | Self::Unnamed)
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
            _ if form.is_least() => Some(say::team::so_many_failed(count)),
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
        let tells_the_rest = !matches!(form, Form::Asking | Form::Unnamed);
        let at_work = groups.at_work(form).filter(|_| tells_the_rest);
        let rest = joined(at_work.into_iter().chain(aside()));
        let quiet = match rest.is_empty() {
            true => needs_you,
            false => say::crew::and_then(needs_you, rest),
        };
        let bright = match form {
            Form::Unnamed => say::crew::agents(asks.len()),
            _ => listed(asks),
        };
        (bright, quiet)
    } else if form.is_least() && !works.is_empty() {
        (say::team::at_work(works.len()), String::new())
    } else if form.is_least() && !waits.is_empty() {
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
mod tests;
