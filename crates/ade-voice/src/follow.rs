use tinyasr::{Event, Options, Session, Word};

use crate::lang::Lang;
use crate::shelf::{SayFail, Shelf};

const SECOND: usize = tinyasr::SAMPLE_RATE as usize;
const ASKS_EVERY: usize = SECOND / 2;
const ENOUGH: usize = SECOND;
const PLENTY: usize = 8 * SECOND;
const ENOUGH_TO_FETCH: usize = 2 * SECOND;
const SHOWS_ANYWAY: usize = 2 * SECOND;
const QUIET_KEPT: usize = SECOND;
const QUIET_LONG: usize = 10 * SECOND;
const CUT_SHORT: &str = "...";
const SURE: f32 = 0.5;
const SURE_AT_THE_END: f32 = 0.3;

pub struct Follower<'m> {
    shelf: &'m Shelf,
    session: Session<'m>,
    lang: Lang,
    lacks: Option<Lang>,
    without: Vec<Lang>,
    said: String,
    turn: Turn,
}

#[derive(Default)]
struct Turn {
    sound: Vec<f32>,
    words: Vec<Word>,
    open: Vec<Word>,
    asked_at: usize,
    speech: usize,
    is_known: bool,
    is_said: bool,
}

impl Turn {
    fn takes(&mut self, events: Vec<Event>) {
        let mut is_committed = false;
        for event in events {
            match event {
                Event::Commit(words) => {
                    self.words.extend(words);
                    is_committed = true;
                }
                Event::Partial { open, tail } => {
                    self.open = open;
                    self.open.extend(tail);
                }
                Event::Replace(_) | Event::Eou { .. } => {}
            }
        }
        self.is_said = is_committed && self.open.is_empty();
    }

    fn begins_again(&mut self) {
        self.words.clear();
        self.open.clear();
    }

    fn text(&self) -> String {
        let mut words = self.words.clone();
        words.extend(self.open.iter().cloned());
        words_of(&words)
    }
}

pub fn words_of(words: &[Word]) -> String {
    let mut text = String::new();
    for word in words {
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text
}

fn beside(said: &str, more: &str) -> String {
    match (said.is_empty(), more.is_empty()) {
        (true, _) => more.to_owned(),
        (_, true) => said.to_owned(),
        _ => format!("{said} {more}"),
    }
}

fn session(shelf: &Shelf, lang: Lang) -> Result<Session<'_>, SayFail> {
    let models = shelf.models(lang)?;
    Session::new(models, lang.code(), Options::default()).map_err(|_| SayFail::Failed)
}

impl<'m> Follower<'m> {
    pub fn new(shelf: &'m Shelf, first: Lang) -> Result<Self, SayFail> {
        Ok(Self {
            session: session(shelf, first)?,
            shelf,
            lang: first,
            lacks: None,
            without: Vec::new(),
            said: String::new(),
            turn: Turn::default(),
        })
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn is_known(&self) -> bool {
        self.turn.is_known || !self.said.is_empty()
    }

    pub fn lacks(&self) -> Option<Lang> {
        self.lacks
    }

    pub fn text(&self) -> String {
        let is_shown = self.turn.is_known || self.turn.speech >= SHOWS_ANYWAY;
        match is_shown && self.lacks.is_none() {
            true => beside(&self.said, &self.turn.text()),
            false => self.said.clone(),
        }
    }

    pub fn hears(&mut self, sound: &[f32]) {
        self.turn.sound.extend_from_slice(sound);
        if !self.asks(SURE) {
            let events = self.session.push(sound);
            self.turn.takes(events);
        }
        self.goes_to_the_next();
        self.forgets_the_quiet();
    }

    fn goes_to_the_next(&mut self) {
        if self.turn.is_said && !self.turn.is_known {
            self.asks(SURE_AT_THE_END);
        }
        if self.turn.is_said && self.lacks.is_none() {
            self.said = beside(&self.said, &self.turn.text());
            self.turn = Turn::default();
        }
    }

    fn forgets_the_quiet(&mut self) {
        let turn = &mut self.turn;
        let is_quiet = turn.words.is_empty() && turn.open.is_empty() && turn.speech == 0;
        if self.lacks.is_none() && is_quiet && turn.sound.len() > QUIET_LONG {
            let gone = turn.sound.len() - QUIET_KEPT;
            turn.sound.drain(..gone);
            turn.asked_at = 0;
        }
    }

    fn asks(&mut self, sure: f32) -> bool {
        let is_the_end = sure < SURE;
        let is_early = self.turn.sound.len() < self.turn.asked_at + ASKS_EVERY;
        if self.lacks.is_some() || !is_the_end && (is_early || self.turn.speech >= PLENTY) {
            return false;
        }
        let Some(ear) = self.shelf.ear(self.lang.pack()) else {
            self.turn.is_known = true;
            return false;
        };
        self.turn.asked_at = self.turn.sound.len();
        let speech = ear.speech(&self.turn.sound).unwrap_or_default().len();
        if speech == 0 || !is_the_end && (speech < ENOUGH || speech == self.turn.speech) {
            return false;
        }
        self.turn.speech = speech;
        let known = Lang::ALL.into_iter();
        let codes: Vec<&str> = known
            .filter(|lang| !self.without.contains(lang))
            .map(Lang::code)
            .collect();
        let heard = ear.detect(&self.turn.sound, &codes);
        let heard = heard.filter(|(_, p)| *p >= sure);
        let heard = heard.and_then(|(code, p)| Some((Lang::of_code(&code)?, p)));
        let Some((lang, p)) = heard else {
            return false;
        };
        if lang == self.lang {
            self.turn.is_known = true;
        } else if self.shelf.has(lang) {
            return self.turns_to(lang);
        } else if speech >= ENOUGH_TO_FETCH && p >= SURE {
            self.lacks = Some(lang);
        }
        false
    }

    fn turns_to(&mut self, lang: Lang) -> bool {
        let session = match session(self.shelf, lang) {
            Ok(session) => session,
            Err(fail) => {
                if let SayFail::BadPack(pack) = fail {
                    pack.leaves(self.shelf.home());
                }
                self.without.push(lang);
                return false;
            }
        };
        (self.session, self.lang) = (session, lang);
        self.turn.is_known = true;
        self.turn.begins_again();
        let heard = self.session.push(&self.turn.sound);
        self.turn.takes(heard);
        true
    }

    pub fn has_come(&mut self) {
        if let Some(lang) = self.lacks.take() {
            self.turns_to(lang);
            self.goes_to_the_next();
        }
    }

    pub fn does_not_come(&mut self) {
        if let Some(lang) = self.lacks.take() {
            self.without.push(lang);
            self.turn.is_known = true;
            self.goes_to_the_next();
        }
    }

    pub fn is_over(&mut self) -> bool {
        if !self.turn.is_known {
            self.asks(SURE_AT_THE_END);
        }
        self.lacks.is_none()
    }

    pub fn ends(mut self) -> (String, Lang) {
        let shown = self.turn.text();
        let events = self.session.finish();
        self.turn.takes(events);
        let last = match self.turn.text() {
            blank if blank.is_empty() => shown,
            last => last,
        };
        let text = beside(&self.said, &last);
        (text.trim_end_matches(CUT_SHORT).to_owned(), self.lang)
    }
}
