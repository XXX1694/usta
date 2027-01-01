use ade_core::one_press::Answer;
use ade_core::{SessionId, TaskSession, TraceEvent, UserReply};
use ade_host::lamp::{LONGEST_PHRASE, Offer, on_one_line};
use ade_host::{Roll, Waits};
use ade_words as say;
use chrono::{DateTime, Utc};

use crate::home::wants::Wants;
use crate::trouble;

const LONGEST_NAME: usize = 28;
const ENDS: [char; 4] = ['.', '!', '?', '…'];
const BETWEEN: &str = " · ";

#[derive(Clone, Debug, PartialEq)]
pub enum Press {
    Opens(Option<SessionId>),
    Replies(UserReply),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Rule,
    Words {
        words: String,
        is_inner: bool,
        press: Option<Press>,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Says {
    pub waiting: usize,
    pub tip: String,
    pub lines: Vec<Line>,
}

fn said(words: impl Into<String>) -> Line {
    Line::Words {
        words: words.into(),
        is_inner: false,
        press: None,
    }
}

fn inside(words: impl Into<String>, press: Option<Press>) -> Line {
    Line::Words {
        words: words.into(),
        is_inner: true,
        press,
    }
}

fn pressed(words: impl Into<String>, press: Press) -> Line {
    Line::Words {
        words: words.into(),
        is_inner: false,
        press: Some(press),
    }
}

fn cut_to(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let kept: String = text.chars().take(most.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

pub fn last_phrase(text: &str) -> String {
    let whole = on_one_line(text);
    if whole.chars().count() <= LONGEST_PHRASE {
        return whole;
    }
    let mut begins = 0;
    let mut letters = whole.char_indices().peekable();
    while let Some((at, letter)) = letters.next() {
        let goes_on = letters.peek().is_some_and(|(_, next)| *next == ' ');
        if ENDS.contains(&letter) && goes_on {
            begins = at + letter.len_utf8();
        }
    }
    cut_to(whole[begins..].trim(), LONGEST_PHRASE)
}

fn answers_of(card: &TraceEvent, wants: &Wants) -> Option<Vec<Line>> {
    let offer = Offer::of(card)?;
    let read = offer.read.into_iter().map(|it| inside(it, None));
    let follows = wants.follows.iter().map(|what| inside(what.said(), None));
    let answers = offer.answers.into_iter().map(|(answer, reply)| {
        let words = match answer {
            Answer::Allow => say::cards::allow().to_owned(),
            Answer::Deny => say::cards::deny().to_owned(),
            Answer::Option(option) => option,
        };
        inside(words, Some(Press::Replies(reply)))
    });
    Some(read.chain(follows).chain(answers).collect())
}

fn without_a_card(session: &TaskSession, now: DateTime<Utc>) -> String {
    let told = trouble::line(session, now).or_else(|| session.attention_said());
    let told = told.filter(|told| !told.trim().is_empty());
    told.unwrap_or_else(|| say::signal::wait_for_you().to_owned())
}

fn lines_of(waits: &Waits, now: DateTime<Utc>) -> Vec<Line> {
    let session = &*waits.session;
    let card = waits.card.as_deref();
    let wants = card.and_then(Wants::of_event);
    let phrase = match &wants {
        Some(wants) => last_phrase(&wants.title),
        None => last_phrase(&without_a_card(session, now)),
    };
    let name = cut_to(&on_one_line(session.shown_title()), LONGEST_NAME);
    let opens = Press::Opens(Some(session.id));
    let mut lines = vec![pressed(format!("{name}: {phrase}"), opens)];
    let answers = card
        .zip(wants)
        .and_then(|(card, wants)| answers_of(card, &wants));
    lines.extend(answers.unwrap_or_default());
    lines
}

impl Says {
    pub fn of(roll: &Roll, now: DateTime<Utc>) -> Self {
        if !roll.says_something() {
            return Self::default();
        }
        let rests = |waits: &&Waits| waits.card.is_none() && waits.session.waits_for_time(now);
        let waiting = roll.waiting() - roll.waits.iter().filter(rests).count();
        let works = (roll.works > 0).then(|| say::menu_bar::at_work(roll.works));
        let waits = (waiting > 0).then(|| say::menu_bar::wait(waiting));
        let mut lines: Vec<Line> = works.iter().cloned().map(said).collect();
        if !roll.waits.is_empty() && !lines.is_empty() {
            lines.push(Line::Rule);
        }
        lines.extend(roll.waits.iter().flat_map(|waits| lines_of(waits, now)));
        if roll.more > 0 {
            let more = say::menu_bar::more_wait(roll.more);
            lines.push(pressed(more, Press::Opens(None)));
        }
        lines.push(Line::Rule);
        lines.push(pressed(say::menu_bar::open_usta(), Press::Opens(None)));
        let tip: Vec<String> = works.into_iter().chain(waits).collect();
        Self {
            waiting,
            tip: tip.join(BETWEEN),
            lines,
        }
    }

    pub fn is_dark(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn count(&self) -> String {
        match self.waiting {
            0 => String::new(),
            waiting => waiting.to_string(),
        }
    }

    pub fn press(&self, at: usize) -> Option<&Press> {
        match self.lines.get(at)? {
            Line::Words { press, .. } => press.as_ref(),
            Line::Rule => None,
        }
    }
}
