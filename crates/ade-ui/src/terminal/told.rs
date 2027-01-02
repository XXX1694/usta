use ade_terminal::reading::{Reading, Screen};
use ade_words as say;
use chrono::{DateTime, Utc};

use super::{Link, TerminalView};
use crate::format::home_path;

impl TerminalView {
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn launched_at(&self) -> DateTime<Utc> {
        self.launched_at
    }

    pub fn exit(&self) -> Option<Option<i32>> {
        self.exit
    }

    pub fn signal(&self) -> Option<i32> {
        self.signal
    }

    pub fn was_let_go(&self) -> bool {
        self.is_let_go
    }

    pub fn last_lines(&self, count: usize) -> Option<String> {
        let screen = self.screen_text()?;
        let lines: Vec<&str> = screen
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.trim().is_empty())
            .collect();
        let last = lines.get(lines.len().saturating_sub(count)..)?;
        (!last.is_empty()).then(|| last.join("\n"))
    }

    fn screen(&self) -> Option<Screen> {
        match &self.link {
            Link::Live(terminal) => Some(Screen::of(&terminal.lines())),
            _ => None,
        }
    }

    fn reading(&self) -> Reading {
        let reading = self
            .screen()
            .map_or(Reading::Unclear, |screen| screen.reading());
        if reading == Reading::Rests {
            self.has_rested.set(true);
        }
        reading
    }

    pub fn shows_a_choice(&self) -> bool {
        self.reading() == Reading::Asks
    }

    pub(crate) fn waits_for_more(&mut self) {
        if let Link::Live(terminal) = &self.link
            && terminal.take_wakeup()
        {
            self.stale = true;
        }
    }

    pub(crate) fn question(&self) -> String {
        self.screen()
            .map(|screen| screen.question())
            .unwrap_or_default()
    }

    pub fn takes_no_message(&self) -> bool {
        match self.reading() {
            Reading::Asks => true,
            Reading::Unclear => self.has_rested.get(),
            Reading::Rests => false,
        }
    }

    pub fn draft(&self) -> Option<String> {
        self.screen().and_then(|screen| screen.draft())
    }

    pub fn holds_a_draft(&self) -> bool {
        self.screen().is_some_and(|screen| screen.holds_a_draft())
    }

    pub fn has_put_a_draft_by(&self) -> bool {
        self.screen()
            .is_some_and(|screen| screen.has_put_a_draft_by())
    }

    pub fn failure(&self) -> Option<&str> {
        match &self.link {
            Link::Failed(failure) => Some(&failure.reason),
            _ => None,
        }
    }

    pub fn told_failure(&self) -> Option<String> {
        let Link::Failed(failure) = &self.link else {
            return None;
        };
        let why = match &failure.missing {
            Some(folder) => say::panel::no_folder_for_a_terminal(home_path(folder)),
            None => failure.reason.clone(),
        };
        Some(say::window::terminal_did_not_start(why))
    }

    pub fn screen_text(&self) -> Option<String> {
        match &self.link {
            Link::Live(terminal) => Some(terminal.screen_text()),
            _ => None,
        }
    }

    pub fn history(&self) -> usize {
        match &self.link {
            Link::Live(terminal) => terminal.history(),
            _ => 0,
        }
    }

    pub fn whole_text(&self) -> Option<String> {
        match &self.link {
            Link::Live(terminal) => Some(terminal.whole_text()),
            _ => None,
        }
    }
}
