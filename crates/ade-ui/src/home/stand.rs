use ade_core::{Project, TaskSession};
use ade_words as say;

use super::Entry;
use crate::cockpit::HomeKey;
use crate::names::short_title;
use crate::queue::morning::{Night, When};
use crate::signal::Sign;

const NAME_IN_A_SENTENCE: usize = 24;
const CUT: char = '…';
const ENDS_A_NAME: [char; 3] = ['…', '!', '?'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum About {
    You,
    Unsent,
    Night,
    Away,
    Working,
    Queue,
    Ready,
}

pub(super) type Sentences = Vec<(About, String)>;

pub(super) fn joined<'a>(sentences: impl Iterator<Item = &'a str>) -> String {
    sentences.collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Stand {
    pub(super) waiting: usize,
    pub(super) working: usize,
    pub(super) queued: usize,
    pub(super) ready: usize,
    pub(super) the_ready_one: Option<String>,
    pub(super) unsent: usize,
    pub(super) the_unsent_one: Option<String>,
    pub(super) away: News,
    pub(super) night: Option<(Night, When)>,
    pub(super) first_project: Option<String>,
    pub(super) is_empty: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct News {
    pub(super) ready: usize,
    pub(super) failed: usize,
    pub(super) the_one: Option<String>,
}

impl News {
    fn of(entries: &[Entry]) -> Self {
        let away = entries
            .iter()
            .filter(|entry| entry.section == HomeKey::Away);
        let (failed, ready): (Vec<&Entry>, Vec<&Entry>) =
            away.partition(|entry| entry.line.sign == Sign::Failed);
        Self {
            ready: ready.len(),
            failed: failed.len(),
            the_one: ready
                .first()
                .map(|entry| name_in_a_sentence(&entry.session)),
        }
    }

    fn told(&self, is_named: bool) -> Option<String> {
        let name = self.the_one.as_deref().filter(|_| is_named);
        let ready = match (self.ready, name) {
            (0, _) => None,
            (1, Some(name)) => Some(say::home::away_the_one(name)),
            (many, _) => Some(say::home::away_ready(many)),
        };
        let failed = (self.failed > 0).then(|| say::home::away_failed(self.failed));
        let what: Vec<String> = ready.into_iter().chain(failed).collect();
        (!what.is_empty()).then(|| with_one_end(say::home::while_away_what(what.join(", "))))
    }
}

fn with_one_end(mut said: String) -> String {
    let whole = said.trim_end_matches('.').len();
    if whole < said.len() && said[..whole].ends_with(ENDS_A_NAME) {
        said.truncate(whole);
    }
    said
}

fn name_in_a_sentence(session: &TaskSession) -> String {
    short_title(
        session.shown_title(),
        session.given_title.is_some(),
        |name| name.chars().count() <= NAME_IN_A_SENTENCE,
    )
}

impl Stand {
    pub(super) fn of(entries: &[Entry], queued: usize, night: Option<(Night, When)>) -> Self {
        let count = |key: HomeKey| entries.iter().filter(|entry| entry.section == key).count();
        let (unsent, ready): (Vec<&Entry>, Vec<&Entry>) =
            entries.iter().partition(|entry| entry.waits_to_be_sent());
        let ready: Vec<&Entry> = ready
            .into_iter()
            .filter(|entry| entry.section == HomeKey::Review)
            .collect();
        let named = |all: &[&Entry]| {
            let name = name_in_a_sentence(&all.first()?.session);
            (!name.ends_with(CUT)).then_some(name)
        };
        let away = News::of(entries);
        Self {
            waiting: count(HomeKey::NeedsYou)
                + away.failed
                + night.map_or(0, |(night, _)| night.failed),
            working: count(HomeKey::Working),
            queued,
            ready: ready.len(),
            the_ready_one: named(&ready),
            unsent: unsent.len(),
            the_unsent_one: named(&unsent),
            away,
            night,
            first_project: None,
            is_empty: entries.is_empty() && queued == 0 && night.is_none(),
        }
    }

    pub(super) fn lies_under_the_capsule(&self, night_is_told: bool) -> usize {
        let above = self.night.filter(|_| night_is_told);
        let above = above.map_or(0, |(night, _)| night.failed);
        self.waiting.saturating_sub(above)
    }

    pub(super) fn begins_in(self, project: Option<&Project>) -> Self {
        let first_project = project.filter(|_| self.is_empty);
        Self {
            first_project: first_project.map(|project| project.name.clone()),
            ..self
        }
    }

    pub(super) fn said(&self, fits: impl Fn(&str) -> bool) -> Sentences {
        let named = self.told(true);
        match fits(&joined(named.iter().map(|(_, said)| said.as_str()))) {
            true => named,
            false => self.told(false),
        }
    }

    fn unsent_told(&self, is_named: bool) -> Option<String> {
        let name = self.the_unsent_one.as_deref().filter(|_| is_named);
        match (self.unsent, name) {
            (0, _) => None,
            (1, Some(name)) => Some(with_one_end(say::home::one_is_not_sent(name))),
            (many, _) => Some(say::home::are_not_sent(many)),
        }
    }

    fn told(&self, is_named: bool) -> Sentences {
        let the_ready_one = self.the_ready_one.as_deref().filter(|_| is_named);
        let unsent = self.unsent_told(is_named);
        let calm = unsent.clone().filter(|_| self.waiting == 0);
        let unsent = unsent.filter(|_| self.waiting > 0);
        let first = match (self.waiting, self.is_empty) {
            (0, true) => match self.first_project.as_deref() {
                Some(name) if is_named => say::home::what_to_do_in(name),
                Some(_) => say::new_session::what_should_claude_do().to_owned(),
                None => say::home::nothing_is_running().to_owned(),
            },
            (0, false) => calm.unwrap_or_else(|| say::home::nothing_needs_you().to_owned()),
            (many, _) => say::home::need_you(many),
        };
        let first = (About::You, first);
        if let Some((night, when)) = self.night {
            let night = (About::Night, night.told(when));
            let unsent = unsent.map(|said| (About::Unsent, said));
            return std::iter::once(first)
                .chain(unsent)
                .chain([night])
                .collect();
        }
        let working = (self.working > 0).then(|| say::home::at_work(self.working));
        let away = self.away.told(is_named);
        let ready = match (self.ready, the_ready_one) {
            _ if away.is_some() => None,
            (0, _) => None,
            (1, Some(name)) => Some(with_one_end(say::home::one_is_ready(name))),
            (many, _) => Some(say::home::are_ready(many)),
        };
        let queued = (self.queued > 0).then(|| say::queue::so_many_in_the_queue(self.queued));
        let rest = [
            (About::Unsent, unsent),
            (About::Away, away),
            (About::Working, working),
            (About::Queue, queued),
            (About::Ready, ready),
        ];
        let rest = rest.into_iter();
        let rest = rest.filter_map(|(about, said)| Some((about, said?)));
        std::iter::once(first).chain(rest).collect()
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    fn whole(sentences: &Sentences) -> String {
        joined(sentences.iter().map(|(_, said)| said.as_str()))
    }

    fn told_in(room: usize, stand: (usize, usize, usize), tongue: Tongue) -> String {
        let (waiting, working, ready) = stand;
        let stand = Stand {
            waiting,
            working,
            queued: 0,
            ready,
            the_ready_one: Some("Rate limit headers".to_owned()),
            unsent: 0,
            the_unsent_one: None,
            is_empty: waiting + working + ready == 0,
            away: News::default(),
            night: None,
            first_project: None,
        };
        let fits = |whole: &str| whole.chars().count() <= room;
        whole(&said_in(tongue, || stand.said(fits)))
    }

    #[test]
    fn one_sentence_says_how_things_stand() {
        for (stand, english, russian) in [
            ((0, 0, 0), "Nothing is running.", "Ничего не запущено."),
            (
                (0, 3, 1),
                "Nothing needs you. Three working. Rate limit headers is ready.",
                "Вас ничего не ждёт. Три в работе. Готово: Rate limit headers.",
            ),
            ((1, 0, 0), "One needs you.", "Одна сессия ждёт вас."),
            (
                (2, 3, 1),
                "Two need you. Three working. Rate limit headers is ready.",
                "Две сессии ждут вас. Три в работе. Готово: Rate limit headers.",
            ),
            (
                (5, 1, 2),
                "Five need you. One working. Two ready.",
                "Пять сессий ждут вас. Одна в работе. Готовы две.",
            ),
            (
                (21, 21, 21),
                "21 need you. 21 working. 21 ready.",
                "21 сессия ждёт вас. 21 в работе. Готова 21.",
            ),
            (
                (0, 2, 5),
                "Nothing needs you. Two working. Five ready.",
                "Вас ничего не ждёт. Две в работе. Готово пять.",
            ),
        ] {
            let said = |tongue| told_in(80, stand, tongue);
            assert_eq!(said(Tongue::English), english);
            assert_eq!(said(Tongue::Russian), russian);
        }
    }

    #[test]
    fn a_name_that_was_cut_ends_the_sentence_itself() {
        for (name, russian) in [
            ("Добавь в меню раф и…", "Готово: Добавь в меню раф и…"),
            ("Где тут меню?", "Готово: Где тут меню?"),
            ("Добавь в меню раф", "Готово: Добавь в меню раф."),
        ] {
            let stand = Stand {
                ready: 1,
                the_ready_one: Some(name.to_owned()),
                ..Stand::default()
            };
            let said = whole(&said_in(Tongue::Russian, || stand.said(|_| true)));
            assert_eq!(said, format!("Вас ничего не ждёт. {russian}"));
        }
        assert_eq!(with_one_end("Rate limits…".to_owned()), "Rate limits…");
    }

    #[test]
    fn the_ready_one_is_named_only_in_a_sentence_of_one_line() {
        let calm = (0, 5, 1);
        assert_eq!(
            told_in(40, calm, Tongue::English),
            "Nothing needs you. Five working. One ready."
        );
        assert_eq!(
            told_in(40, calm, Tongue::Russian),
            "Вас ничего не ждёт. Пять в работе. Готова одна."
        );
    }

    #[test]
    fn what_happened_while_nobody_looked_comes_first() {
        let news = |ready, failed| News {
            ready,
            failed,
            the_one: Some("Rate limit headers".to_owned()),
        };
        let told = |waiting, away, room, tongue| {
            let stand = Stand {
                waiting,
                working: 3,
                queued: 0,
                ready: 1,
                the_ready_one: Some("Seen before".to_owned()),
                unsent: 0,
                the_unsent_one: None,
                away,
                night: None,
                first_project: None,
                is_empty: false,
            };
            let fits = |whole: &str| whole.chars().count() <= room;
            whole(&said_in(tongue, || stand.said(fits)))
        };
        assert_eq!(
            told(3, news(2, 1), 200, Tongue::English),
            "Three need you. While you were away two got ready, one failed. Three working."
        );
        assert_eq!(
            told(3, news(2, 1), 200, Tongue::Russian),
            "Три сессии ждут вас. Пока вас не было, две готовы, одна не вышла. Три в работе."
        );
        assert_eq!(
            told(0, news(1, 0), 200, Tongue::English),
            "Nothing needs you. While you were away Rate limit headers got ready. Three working."
        );
        assert_eq!(
            told(0, news(1, 0), 60, Tongue::Russian),
            "Вас ничего не ждёт. Пока вас не было, одна готова. Три в работе."
        );
        assert_eq!(
            told(1, news(0, 1), 200, Tongue::Russian),
            "Одна сессия ждёт вас. Пока вас не было, одна не вышла. Три в работе."
        );
    }

    #[test]
    fn after_a_night_the_sentence_is_short() {
        let night = Night {
            done: 3,
            checked: 2,
            failed: 1,
            works: 4,
            ..Night::default()
        };
        let stand = Stand {
            waiting: 2,
            working: 1,
            queued: 3,
            ready: 1,
            the_ready_one: None,
            unsent: 0,
            the_unsent_one: None,
            away: News::default(),
            night: Some((night, When::Overnight)),
            first_project: None,
            is_empty: false,
        };
        let said = said_in(Tongue::Russian, || stand.said(|_| true));
        assert_eq!(
            whole(&said),
            "Две сессии ждут вас. За ночь готово 3 из 8, проверено 2."
        );
    }

    #[test]
    fn a_first_project_is_asked_about_and_not_called_idle() {
        let project = Project::new("harbor", "/work/harbor");
        let told = |stand: Stand, room: usize, tongue| {
            let stand = stand.begins_in(Some(&project));
            let fits = |whole: &str| whole.chars().count() <= room;
            whole(&said_in(tongue, || stand.said(fits)))
        };
        let empty = || Stand {
            is_empty: true,
            ..Stand::default()
        };
        assert_eq!(told(empty(), 80, Tongue::Russian), "Что сделать в harbor?");
        assert_eq!(told(empty(), 10, Tongue::Russian), "Что сделать Claude?");
        let works = Stand {
            working: 1,
            ..Stand::default()
        };
        assert_eq!(
            told(works, 80, Tongue::Russian),
            "Вас ничего не ждёт. Одна в работе."
        );
    }
}
