use super::heredoc::Heredoc;
use super::{Line, Role, SUBSTITUTED, Scanner};

impl Scanner {
    pub(super) fn input(&mut self, line: &mut Line) -> Option<()> {
        if line.testing {
            line.close_word();
            return Some(());
        }
        if self.eat('(') {
            self.nested(')')?;
            line.word().push_str(SUBSTITUTED);
            return Some(());
        }
        line.close_before_redirect();
        if self.eat('<') {
            if self.eat('<') {
                line.role = Role::Given;
                return Some(());
            }
            let indented = self.eat('-');
            let mark = self.mark()?;
            let number = self.met;
            self.met += 1;
            line.step.awaits.push(number);
            self.heredocs.push(Heredoc {
                number,
                mark,
                indented,
            });
            return Some(());
        }
        if !self.eat('&') {
            self.eat('>');
        }
        line.role = Role::Skipped;
        Some(())
    }

    pub(super) fn output(&mut self, line: &mut Line) -> Option<()> {
        if line.testing {
            line.close_word();
            return Some(());
        }
        if line.ends_in_arrow() {
            line.word().push('>');
            return Some(());
        }
        if self.eat('(') {
            self.nested(')')?;
            line.word().push_str(SUBSTITUTED);
            return Some(());
        }
        line.close_before_redirect();
        let duplicates = !self.eat('>')
            && !self.eat('|')
            && self.eat('&')
            && self
                .peek()
                .is_some_and(|next| next == '-' || next.is_ascii_digit());
        line.role = if duplicates {
            Role::Skipped
        } else {
            Role::Written
        };
        Some(())
    }
}
