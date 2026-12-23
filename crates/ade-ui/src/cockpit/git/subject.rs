use ade_core::{TaskSession, TimelineItem, TraceEvent, TracePayload};

use crate::cockpit::Cockpit;

const LONGEST: usize = 60;
const FEWEST_WORDS: usize = 2;
const CUT: char = '…';
const NOT_A_TASK: [char; 2] = ['/', '<'];
const MENTION: char = '@';
const ENDS: [char; 5] = ['.', '!', '?', ',', ':'];

fn subject(asked: &str) -> Option<String> {
    let line = asked.lines().map(str::trim).find(|line| !line.is_empty())?;
    if line.starts_with(NOT_A_TASK) {
        return None;
    }
    let words = line
        .split_whitespace()
        .skip_while(|word| word.starts_with(MENTION));
    let mut kept = String::new();
    let mut count = 0;
    for word in words {
        let room = LONGEST.saturating_sub(kept.chars().count());
        if word.chars().count() + usize::from(count > 0) > room {
            break;
        }
        if count > 0 {
            kept.push(' ');
        }
        kept.push_str(word);
        count += 1;
    }
    (count >= FEWEST_WORDS).then(|| kept.trim_end_matches(ENDS).to_owned())
}

fn text_of(prompt: &TraceEvent) -> &str {
    match &prompt.payload {
        TracePayload::Text { text } => text,
        _ => &prompt.summary,
    }
}

impl Cockpit {
    pub fn can_commit(&self) -> bool {
        self.shown_session()
            .and_then(|id| self.state.session(id))
            .and_then(|session| self.git_of(session))
            .is_some_and(|git| !git.files.is_empty())
    }

    pub fn commit_subject(&self, session: &TaskSession) -> Option<String> {
        let committed = self.git_of(session)?.snapshot.committed_at;
        let is_new = |prompt: &TraceEvent| {
            committed.is_none_or(|committed| prompt.started_at.timestamp() > committed)
        };
        let prompts = self.state.timeline(session.id)?.items().iter().rev();
        let asked = prompts.filter_map(|item| match item {
            TimelineItem::Prompt(prompt) => Some(&**prompt),
            _ => None,
        });
        let first = asked
            .take_while(|prompt| is_new(prompt))
            .filter_map(|prompt| Some((prompt, subject(text_of(prompt))?)))
            .last();
        let (prompt, said) = first?;
        let opens = text_of(prompt) == session.prompt;
        let named = Some(&session.title).filter(|title| opens && !title.ends_with(CUT));
        named.and_then(|title| subject(title)).or(Some(said))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_becomes_one_short_line() {
        for (asked, named) in [
            ("Fix the cart.", Some("Fix the cart")),
            (
                "\n  Make the page dark!\nand the menu",
                Some("Make the page dark"),
            ),
            ("@cart.js:3 rename this", Some("rename this")),
            (
                "Посчитай товары в корзине",
                Some("Посчитай товары в корзине"),
            ),
            (
                "Find every place where the total of the cart is counted twice and repair it",
                Some("Find every place where the total of the cart is counted"),
            ),
            ("yes", None),
            ("/compact now", None),
            ("<task-notification> done", None),
            ("", None),
        ] {
            assert_eq!(subject(asked).as_deref(), named, "{asked}");
        }
    }
}
