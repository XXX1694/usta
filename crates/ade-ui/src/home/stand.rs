use ade_core::TaskSession;
use ade_words as say;

use super::Entry;
use crate::cockpit::HomeKey;
use crate::names::short_title;

const NAME_IN_A_SENTENCE: usize = 24;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Stand {
    pub(super) waiting: usize,
    pub(super) working: usize,
    pub(super) ready: usize,
    pub(super) the_ready_one: Option<String>,
    pub(super) is_empty: bool,
}

fn name_in_a_sentence(session: &TaskSession) -> String {
    short_title(&session.title, session.given_title.is_some(), |name| {
        name.chars().count() <= NAME_IN_A_SENTENCE
    })
}

impl Stand {
    pub(super) fn of(entries: &[Entry]) -> Self {
        let count = |key: HomeKey| entries.iter().filter(|entry| entry.section == key).count();
        let mut ready = entries
            .iter()
            .filter(|entry| entry.section == HomeKey::Review);
        Self {
            waiting: count(HomeKey::NeedsYou),
            working: count(HomeKey::Working),
            ready: count(HomeKey::Review),
            the_ready_one: ready.next().map(|entry| name_in_a_sentence(&entry.session)),
            is_empty: entries.is_empty(),
        }
    }

    pub(super) fn said(&self) -> (String, String) {
        let first = match (self.waiting, self.is_empty) {
            (0, true) => say::home::nothing_is_running().to_owned(),
            (0, false) => say::home::nothing_needs_you().to_owned(),
            (many, _) => say::home::need_you(many),
        };
        let working = (self.working > 0).then(|| say::home::at_work(self.working));
        let ready = match (self.ready, &self.the_ready_one) {
            (0, _) => None,
            (1, Some(name)) => Some(say::home::one_is_ready(name)),
            (many, _) => Some(say::home::are_ready(many)),
        };
        let rest = working.into_iter().chain(ready);
        (first, rest.map(|part| format!(" {part}")).collect())
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    fn told(waiting: usize, working: usize, ready: usize, tongue: Tongue) -> String {
        let stand = Stand {
            waiting,
            working,
            ready,
            the_ready_one: Some("Rate limit headers".to_owned()),
            is_empty: waiting + working + ready == 0,
        };
        let (first, second) = said_in(tongue, || stand.said());
        first + &second
    }

    #[test]
    fn one_sentence_says_how_things_stand() {
        for (stand, english, russian) in [
            ((0, 0, 0), "Nothing is running.", "Ничего не запущено."),
            (
                (0, 3, 1),
                "Nothing needs you. Three working. Rate limit headers is ready.",
                "Ничего не ждёт вас. Три в работе. Готова Rate limit headers.",
            ),
            ((1, 0, 0), "One needs you.", "Одна задача ждёт вас."),
            (
                (2, 3, 1),
                "Two need you. Three working. Rate limit headers is ready.",
                "Две задачи ждут вас. Три в работе. Готова Rate limit headers.",
            ),
            (
                (5, 1, 2),
                "Five need you. One working. Two ready.",
                "Пять задач ждут вас. Одна в работе. Готовы две.",
            ),
            (
                (21, 21, 21),
                "21 need you. 21 working. 21 ready.",
                "21 задача ждёт вас. 21 в работе. Готова 21.",
            ),
        ] {
            let (waiting, working, ready) = stand;
            let said = |tongue| told(waiting, working, ready, tongue);
            assert_eq!(said(Tongue::English), english);
            assert_eq!(said(Tongue::Russian), russian);
        }
    }
}
