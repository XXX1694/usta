use std::rc::Rc;
use std::time::Duration;

use ade_words as say;
use gpui_kit::{Context, Task};

use super::Palette;
use super::rank::typed_on_the_other_keyboard;
use super::rows::{Kind, Row, Section, more_row, spoken_row};
use crate::cockpit::Talked;
use crate::tokens::motion;

const LEAST_LETTERS: usize = 3;
const AT_ONCE: usize = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Asked {
    #[default]
    Nothing,
    Quietly,
    Aloud,
    Answered,
}

#[derive(Default)]
pub(super) struct Talks {
    words: String,
    most: usize,
    rows: Vec<Rc<Row>>,
    asked: Asked,
    has_older_unread: bool,
    _asking: Option<Task<()>>,
}

impl Talks {
    pub(super) fn section(&self) -> Option<Section> {
        (!self.rows.is_empty()).then(|| Section {
            kind: Kind::Talks,
            title: say::commands::in_conversations(),
            told: None,
            rows: self.rows.clone(),
        })
    }

    pub(super) fn is_asked(&self) -> bool {
        matches!(self.asked, Asked::Quietly | Asked::Aloud)
    }

    pub(super) fn note(&self) -> Option<&'static str> {
        match self.asked {
            Asked::Aloud => Some(say::commands::searching()),
            Asked::Answered if self.has_older_unread => Some(say::commands::older_are_read()),
            Asked::Nothing | Asked::Quietly | Asked::Answered => None,
        }
    }
}

impl Palette {
    pub(super) fn seek_in_the_talks(&mut self, typed: &str, cx: &mut Context<Self>) {
        let words = typed.trim();
        if words == self.talks.words {
            return;
        }
        let has_talks = self.cockpit.read(cx).store().is_some();
        if words.chars().count() < LEAST_LETTERS || !has_talks {
            self.talks = Talks::default();
            return;
        }
        words.clone_into(&mut self.talks.words);
        self.talks.most = AT_ONCE;
        self.ask_the_talks(motion::FAST, cx);
    }

    pub(super) fn show_more_talks(&mut self, cx: &mut Context<Self>) {
        self.talks.most += AT_ONCE;
        self.ask_the_talks(Duration::ZERO, cx);
    }

    fn ask_the_talks(&mut self, pause: Duration, cx: &mut Context<Self>) {
        let words = self.talks.words.clone();
        let other = typed_on_the_other_keyboard(&words);
        let ways = vec![words, other];
        let most = self.talks.most + 1;
        self.talks.asked = Asked::Quietly;
        self.talks._asking = Some(cx.spawn(async move |this, cx| {
            let clock = cx.background_executor().clone();
            clock.timer(pause).await;
            let answer = this.update(cx, |this, cx| {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.find_spoken(ways, most, cx))
            });
            let Ok(mut answer) = answer else {
                return;
            };
            let in_time = tokio::select! {
                biased;
                told = &mut answer => Some(told),
                () = clock.timer(motion::REST) => None,
            };
            let told = match in_time {
                Some(told) => told,
                None => {
                    this.update(cx, |this, cx| this.says_it_searches(cx)).ok();
                    answer.await
                }
            };
            this.update(cx, |this, cx| this.hear(told, cx)).ok();
        }));
    }

    pub(super) fn says_it_searches(&mut self, cx: &mut Context<Self>) {
        self.talks.asked = Asked::Aloud;
        self.talks.rows.clear();
        self.seek(cx);
    }

    pub(super) fn hear(&mut self, told: Talked, cx: &mut Context<Self>) {
        let most = self.talks.most;
        let has_more = told.found.len() > most;
        let cockpit = self.cockpit.read(cx);
        let found = told.found.into_iter().take(most);
        let found = found.map(|spoken| spoken_row(cockpit, spoken));
        let rows = found.chain(has_more.then(more_row));
        self.talks.rows = rows.map(Rc::new).collect();
        self.talks.asked = Asked::Answered;
        self.talks.has_older_unread = !told.is_whole;
        self.seek(cx);
    }
}
