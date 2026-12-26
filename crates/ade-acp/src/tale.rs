use std::time::Duration;

use ade_core::EventId;
use tokio::time::Instant;

use crate::said::Chunk;

const COMES_EVERY: Duration = Duration::from_millis(80);
const LONGEST: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Voice {
    Aloud,
    Inside,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Piece {
    pub(crate) voice: Voice,
    pub(crate) message: String,
    pub(crate) index: u32,
    pub(crate) fresh: String,
    pub(crate) whole: String,
}

struct Open {
    voice: Voice,
    given: Option<String>,
    message: String,
    index: u32,
    fresh: String,
    whole: String,
}

pub(crate) struct Tale {
    name: EventId,
    open: Option<Open>,
    due: Option<Instant>,
    told: u64,
}

impl Default for Tale {
    fn default() -> Self {
        Self {
            name: EventId::new(),
            open: None,
            due: None,
            told: 0,
        }
    }
}

impl Tale {
    pub(crate) fn due(&self) -> Option<Instant> {
        self.due
    }

    pub(crate) fn takes(&mut self, voice: Voice, chunk: Chunk) -> Option<Piece> {
        let goes_on = self.open.as_ref().is_some_and(|open| {
            open.voice == voice && open.given == chunk.message && open.whole.len() < LONGEST
        });
        let before = if goes_on { None } else { self.ends() };
        if !goes_on {
            self.told += 1;
        }
        let named = format!("{}-{}", self.name, self.told);
        let open = self.open.get_or_insert_with(|| Open {
            voice,
            message: named,
            given: chunk.message,
            index: 0,
            fresh: String::new(),
            whole: String::new(),
        });
        open.fresh.push_str(&chunk.text);
        open.whole.push_str(&chunk.text);
        self.due.get_or_insert_with(|| Instant::now() + COMES_EVERY);
        before
    }

    pub(crate) fn flush(&mut self) -> Option<Piece> {
        self.due = None;
        let open = self.open.as_mut().filter(|open| !open.fresh.is_empty())?;
        let piece = Piece {
            voice: open.voice,
            message: open.message.clone(),
            index: open.index,
            fresh: std::mem::take(&mut open.fresh),
            whole: open.whole.clone(),
        };
        open.index += 1;
        Some(piece)
    }

    pub(crate) fn ends(&mut self) -> Option<Piece> {
        let last = self.flush();
        self.open = None;
        last
    }

    pub(crate) fn last_words(&self) -> Option<String> {
        let open = self.open.as_ref()?;
        (open.voice == Voice::Aloud).then(|| open.whole.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(message: Option<&str>, text: &str) -> Chunk {
        Chunk {
            message: message.map(str::to_owned),
            text: text.to_owned(),
        }
    }

    #[test]
    fn small_words_are_told_together_and_a_thought_apart() {
        let mut tale = Tale::default();
        for word in ["I ", "will ", "look."] {
            assert_eq!(tale.takes(Voice::Aloud, chunk(None, word)), None);
        }
        let before = tale.takes(Voice::Inside, chunk(None, "Hm")).unwrap();
        assert_eq!((before.fresh.as_str(), before.index), ("I will look.", 0));
        assert_eq!(tale.last_words(), None);
        let thought = tale.flush().unwrap();
        assert_eq!(
            (thought.voice, thought.whole.as_str()),
            (Voice::Inside, "Hm")
        );
        assert_ne!(thought.message, before.message);
        assert_eq!(tale.flush(), None);
    }

    #[test]
    fn a_message_goes_on_by_its_name_and_ends_with_another_deed() {
        let mut tale = Tale::default();
        tale.takes(Voice::Aloud, chunk(Some("m1"), "One"));
        let first = tale.flush().unwrap();
        tale.takes(Voice::Aloud, chunk(Some("m1"), ", two"));
        let second = tale.flush().unwrap();
        assert_eq!((second.index, second.whole.as_str()), (1, "One, two"));
        assert_eq!(first.message, second.message);
        assert_eq!(tale.last_words().as_deref(), Some("One, two"));
        assert_eq!(tale.ends(), None);
        assert_eq!(tale.last_words(), None, "something else came after it");
        tale.takes(Voice::Aloud, chunk(Some("m2"), "Three"));
        assert_ne!(tale.ends().unwrap().message, first.message);
    }

    #[test]
    fn the_same_agent_begun_again_does_not_go_on_with_its_old_message() {
        let names = [Tale::default(), Tale::default()].map(|mut tale| {
            tale.takes(Voice::Aloud, chunk(Some("m1"), "One"));
            tale.flush().unwrap().message
        });
        assert_ne!(names[0], names[1]);
    }

    #[test]
    fn a_message_without_an_end_becomes_several() {
        let mut tale = Tale::default();
        let long = "a".repeat(LONGEST);
        assert_eq!(tale.takes(Voice::Aloud, chunk(None, &long)), None);
        let first = tale.takes(Voice::Aloud, chunk(None, "b")).unwrap();
        assert_eq!(first.whole.len(), LONGEST);
        assert_eq!(tale.last_words().as_deref(), Some("b"));
    }
}
