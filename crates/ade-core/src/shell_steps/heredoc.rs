use std::mem;

use super::{Scanner, Step};

pub(super) struct Heredoc {
    pub(super) number: usize,
    pub(super) mark: String,
    pub(super) indented: bool,
}

impl Scanner {
    pub(super) fn mark(&mut self) -> Option<String> {
        while self.peek().is_some_and(|next| matches!(next, ' ' | '\t')) {
            self.at += 1;
        }
        let mut mark = String::new();
        while let Some(next) = self.peek() {
            if next.is_whitespace() || matches!(next, ';' | '|' | '&' | '<' | '>' | '(' | ')') {
                break;
            }
            self.at += 1;
            match next {
                '\'' => mark.push_str(&self.quoted()?),
                '"' => self.double_quoted(&mut mark)?,
                '\\' => mark.push(self.take()?),
                letter => mark.push(letter),
            }
        }
        (!mark.is_empty()).then_some(mark)
    }

    pub(super) fn skip_heredocs(&mut self) {
        for heredoc in mem::take(&mut self.heredocs) {
            let mut body = String::new();
            while self.at < self.text.len() {
                let line: String = self.text[self.at..]
                    .iter()
                    .take_while(|letter| **letter != '\n')
                    .collect();
                self.at = (self.at + line.chars().count() + 1).min(self.text.len());
                let line = if heredoc.indented {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                if line == heredoc.mark {
                    break;
                }
                body.push_str(line);
                body.push('\n');
            }
            let waits = |step: &&mut Step| step.awaits.contains(&heredoc.number);
            if let Some(step) = self.steps.iter_mut().rev().find(waits) {
                step.awaits.retain(|number| *number != heredoc.number);
                step.given.push(body);
            }
        }
    }
}
