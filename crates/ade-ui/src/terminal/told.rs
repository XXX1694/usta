use chrono::{DateTime, Utc};

use super::{Link, TerminalView};

const FOOT: usize = 2;
const WAYS_OUT: [&str; 2] = ["esc to cancel", "enter to confirm"];

fn ends_in_a_choice(foot: &str) -> bool {
    let foot = foot.to_lowercase();
    WAYS_OUT.iter().any(|way| foot.contains(way))
}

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

    pub fn shows_a_choice(&self) -> bool {
        match &self.link {
            Link::Live(terminal) => ends_in_a_choice(&terminal.foot(FOOT).join("\n")),
            _ => false,
        }
    }

    pub fn failure(&self) -> Option<&str> {
        match &self.link {
            Link::Failed(reason) => Some(reason),
            _ => None,
        }
    }

    pub fn screen_text(&self) -> Option<String> {
        match &self.link {
            Link::Live(terminal) => Some(terminal.screen_text()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_of_claude_code_is_told_from_its_prompt() {
        for foot in [
            " ❯ No, exit\n   Yes, I trust this folder\n enter to confirm · esc to cancel",
            "  ↑/↓ to navigate · s to use this session only · enter to save · esc to cancel",
            " Esc to cancel · Tab to amend · ctrl+e to explain",
        ] {
            assert!(ends_in_a_choice(foot), "{foot}");
        }
        for foot in [
            "❯ \n────────\n  ⏵⏵ auto mode on (shift+tab to cycle) · ← for agents",
            "✻ Thinking… (esc to interrupt)\n❯ \n Opus 5.6 · 40% context",
            "/model   Switch model (currently Opus 5.6)",
        ] {
            assert!(!ends_in_a_choice(foot), "{foot}");
        }
    }
}
