use chrono::{DateTime, Utc};

use super::{Link, TerminalView};

const FOOT: usize = 4;
const WAYS_OUT: [&str; 2] = ["esctocancel", "entertoconfirm"];
const CORNERS: [char; 3] = ['╰', '╭', '├'];
const RULE: &str = "───";

fn is_rule(line: &str) -> bool {
    line.trim_start()
        .trim_start_matches(CORNERS)
        .starts_with(RULE)
}

pub(crate) fn without_gaps(text: &str) -> String {
    text.to_lowercase().split_whitespace().collect()
}

fn ends_in_a_choice(lines: &[String]) -> bool {
    let prompt_ends = lines.iter().rposition(|line| is_rule(line));
    let foot = &lines[prompt_ends.map_or(0, |rule| rule + 1)..];
    let foot = without_gaps(&foot.concat());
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
            Link::Live(terminal) => ends_in_a_choice(&terminal.foot(FOOT)),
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

    pub fn whole_text(&self) -> Option<String> {
        match &self.link {
            Link::Live(terminal) => Some(terminal.whole_text()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEET: [&str; 5] = [
        "enter to confirm · esc to cancel",
        "s to use this session only · enter to save · esc to cancel",
        "Esc to cancel · Tab to amend · ctrl+e to explain",
        "Enter to select · ↑/↓ to navigate · Esc to cancel",
        "Enter to select · Tab/Arrow keys to navigate · ctrl+g to edit in Vim · Esc to cancel",
    ];

    fn wrapped(text: &str, width: usize) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().unwrap();
            let is_full = last.chars().count() + 1 + word.chars().count() > width;
            match (last.is_empty(), is_full) {
                (true, _) => last.push_str(word),
                (false, false) => *last = format!("{last} {word}"),
                (false, true) => lines.push(word.to_owned()),
            }
        }
        lines
    }

    fn screen(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_owned()).collect()
    }

    #[test]
    fn a_choice_of_claude_code_is_seen_at_every_width() {
        for foot in FEET {
            for width in 30..100 {
                let mut lines = screen(&["❯ 1. Yes", "2. No"]);
                lines.extend(wrapped(foot, width));
                let foot = &lines[lines.len().saturating_sub(FOOT)..];
                assert!(ends_in_a_choice(foot), "{width}: {foot:?}");
            }
        }
    }

    #[test]
    fn a_prompt_of_claude_code_is_no_choice() {
        for lines in [
            [
                "❯",
                "────────",
                "⏵⏵ auto mode on (shift+tab to cycle) · ← for agents",
            ]
            .as_slice(),
            &["❯ press Esc to cancel", "────────", "⏵⏵ auto mode on"],
            &[
                "❯ press Esc to",
                "cancel",
                "──── harbor ──",
                "⏵⏵ auto mode on (shift+tab to",
                "cycle)",
            ],
            &["│ ❯ press Esc to cancel │", "╰────────╯", "? for shortcuts"],
            &[
                "✻ Thinking… (esc to interrupt)",
                "❯",
                "Opus 5.6 · 40% context",
            ],
            &["/model   Switch model (currently Opus 5.6)"],
        ] {
            let foot = &lines[lines.len().saturating_sub(FOOT)..];
            assert!(!ends_in_a_choice(&screen(foot)), "{foot:?}");
        }
    }
}
