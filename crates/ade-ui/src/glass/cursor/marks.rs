use std::time::{Duration, Instant};

use ade_devices::live::{Area, Place};

use super::pace::Next;
use crate::agent_look::time;

const WHOLE_TYPING: Duration = Duration::from_millis(420);
const REASON: usize = 34;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    Plain,
    Good,
    Bad,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mark {
    Press { at: Place },
    Trail { from: Place, to: Place },
    Frame { area: Area, failed: bool },
    Step { at: Place, to: Place },
}

#[derive(Clone, Debug)]
pub(super) struct Drawn {
    pub act: u64,
    pub mark: Mark,
    pub begins: Instant,
    pub fades: Option<Instant>,
}

#[derive(Clone, Debug)]
pub(super) struct Said {
    pub words: String,
    pub tone: Tone,
    pub typed_from: Option<Instant>,
    pub until: Option<Instant>,
}

impl Said {
    pub(super) fn shown(
        &self,
        now: Instant,
        calm: bool,
        next: &mut Next,
    ) -> Option<(String, Tone)> {
        if let Some(until) = self.until {
            if now >= until {
                return None;
            }
            *next = next.change(now, until, false);
        }
        let Some(from) = self.typed_from.filter(|_| !calm) else {
            return Some((self.words.clone(), self.tone));
        };
        let letters = self.words.chars().count();
        let verb = self.words.chars().take_while(|letter| *letter != ' ');
        let begun = (verb.count() + 1).min(letters);
        let typed = u32::try_from(letters - begun).unwrap_or(u32::MAX).max(1);
        let each = time::LETTER.min(WHOLE_TYPING / typed);
        let shown = now.saturating_duration_since(from).as_secs_f32() / each.as_secs_f32();
        let shown = begun + shown as usize;
        if shown < letters {
            *next = Next::Frame;
        }
        Some((self.words.chars().take(shown).collect(), self.tone))
    }
}

pub(super) fn reason(why: &str) -> String {
    let first = why.lines().next().unwrap_or_default().trim();
    let mut letters = first.chars();
    let mut said: String = letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .collect();
    said.extend(letters.take(REASON - 1));
    if first.chars().count() > REASON {
        said.truncate(said.trim_end().len());
        said.push('…');
    }
    said
}
