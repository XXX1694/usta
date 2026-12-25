use std::ops::Range;

use regex::Regex;

use crate::acts::Operator;
use crate::ask::{Ask, News};
use crate::key::Key;
use crate::pattern::{pattern, put_instead, split_by};
use crate::text::Text;
use crate::vim::{Hand, Mode, Vim};

const OVER_THE_CHOICE: &str = "'<,'>";

#[derive(Clone, Debug)]
pub(crate) struct Prompt {
    sign: char,
    text: String,
}

struct Swap {
    sought: Regex,
    with: String,
    is_every: bool,
}

impl Prompt {
    pub(crate) fn of(sign: char) -> Self {
        Self {
            sign,
            text: String::new(),
        }
    }

    pub(crate) fn over_the_lines() -> Self {
        Self {
            sign: ':',
            text: OVER_THE_CHOICE.to_owned(),
        }
    }

    pub(crate) fn shown(&self) -> String {
        format!("{}{}", self.sign, self.text)
    }
}

impl Swap {
    fn of(written: &str, before: Option<&Regex>) -> Result<Self, News> {
        let mark = written
            .chars()
            .next()
            .filter(|mark| !mark.is_alphanumeric());
        let mark = mark.ok_or_else(|| News::NotACommand(format!("s{written}")))?;
        let parts = split_by(&written[mark.len_utf8()..], mark);
        let part = |at: usize| parts.get(at).cloned().unwrap_or_default();
        let (sought, with, flags) = (part(0), part(1), part(2));
        let blind = match flags.contains('i') {
            true => r"\c",
            false => "",
        };
        let sought = match sought.is_empty() {
            true => before.cloned(),
            false => pattern(&format!("{blind}{sought}")),
        };
        Ok(Self {
            sought: sought.ok_or_else(|| News::NotAPattern(part(0)))?,
            is_every: flags.contains('g'),
            with,
        })
    }

    fn over(&self, line: &str) -> (String, usize) {
        let (mut made, mut from, mut count) = (String::new(), 0, 0);
        for found in self.sought.captures_iter(line) {
            let Some(whole) = found.get(0) else {
                continue;
            };
            made.push_str(&line[from..whole.start()]);
            made.push_str(&put_instead(&found, &self.with));
            from = whole.end();
            count += 1;
            if !self.is_every {
                break;
            }
        }
        made.push_str(&line[from..]);
        (made, count)
    }
}

fn address(written: &str) -> Option<(&str, &str)> {
    let digits = written.bytes().take_while(u8::is_ascii_digit).count();
    let length = match written.chars().next()? {
        '.' | '$' => 1,
        '\'' if written.starts_with("'<") || written.starts_with("'>") => 2,
        _ => digits,
    };
    (length > 0).then(|| written.split_at(length))
}

impl Vim {
    pub(crate) fn prompts(&mut self, key: Key, hand: &mut Hand<'_>) -> bool {
        let Some(prompt) = &mut self.prompt else {
            return false;
        };
        match key {
            Key::Letter(letter) => {
                prompt.text.push(letter);
                return true;
            }
            Key::Back if prompt.text.pop().is_some() => return true,
            Key::Enter => {}
            _ => {
                self.prompt = None;
                self.pending = Default::default();
                self.recording.forgets();
                return true;
            }
        }
        let Some(prompt) = self.prompt.take() else {
            return true;
        };
        match prompt.sign {
            ':' => {
                if let Err(told) = self.runs(prompt.text.trim(), hand) {
                    hand.asks.push(Ask::Tell(told));
                }
                self.recording.forgets();
            }
            sign => {
                self.recording.ends_with(Key::Letter('n'));
                self.seeks(&prompt.text, sign == '?', hand);
                self.ends_the_command();
            }
        }
        true
    }

    fn line_told(&self, told: &str, text: Text<'_>, at: usize) -> Option<usize> {
        match told {
            "." => Some(text.line_start(at)),
            "$" => Some(text.last_line()),
            "'<" => self.last_lines.as_ref().map(|lines| lines.start),
            "'>" => self
                .last_lines
                .as_ref()
                .map(|lines| text.line_start(lines.end)),
            number => number.parse().ok().map(|line| text.line_numbered(line)),
        }
    }

    fn lines_of<'c>(
        &self,
        command: &'c str,
        text: Text<'_>,
        at: usize,
    ) -> (Option<Range<usize>>, &'c str) {
        if let Some(rest) = command.strip_prefix('%') {
            return (Some(0..text.line_end(text.last_line())), rest);
        }
        let Some((first, rest)) = address(command) else {
            return (None, command);
        };
        let after = rest.strip_prefix(',').and_then(address);
        let (last, rest) = after.unwrap_or((first, rest));
        let first = self.line_told(first, text, at);
        let last = self.line_told(last, text, at);
        let lines = first.zip(last).map(|(first, last)| {
            let (first, last) = (first.min(last), first.max(last));
            first..text.line_end(last)
        });
        (lines, rest)
    }

    fn runs(&mut self, command: &str, hand: &mut Hand<'_>) -> Result<(), News> {
        let text = hand.sheet.text();
        let (lines, name) = self.lines_of(command, text, hand.at);
        let unknown = || News::NotACommand(command.to_owned());
        if name.is_empty() {
            let line = lines.ok_or_else(unknown)?;
            hand.at = text.first_letter(text.line_start(line.end));
            return Ok(());
        }
        let here = text.line_start(hand.at)..text.line_end(hand.at);
        if let Some(swap) = name.strip_prefix("substitute").or_else(|| {
            let rest = name.strip_prefix('s')?;
            rest.starts_with(|mark: char| !mark.is_alphanumeric())
                .then_some(rest)
        }) {
            let swap = Swap::of(swap, self.pattern.as_ref().map(|(sought, _)| sought))?;
            return self.swaps(&swap, lines.unwrap_or(here), hand);
        }
        let asks = match name {
            "w" | "write" => Ask::Save,
            "wa" | "wall" => Ask::SaveAll,
            "q" | "quit" => Ask::Close,
            "q!" | "quit!" => Ask::CloseAnyway,
            "wq" | "x" | "xit" | "exit" => Ask::SaveAndClose,
            "noh" | "nohlsearch" => {
                self.pattern = None;
                Ask::HideTheFound
            }
            "u" | "undo" => Ask::Undo(1),
            "red" | "redo" => Ask::Redo(1),
            "d" | "delete" => {
                hand.at = lines.clone().unwrap_or(here.clone()).start;
                let place = lines.unwrap_or(here);
                self.operates(Operator::Delete, (place, true), hand);
                return Ok(());
            }
            ">" | "<" => {
                let operator = match name {
                    ">" => Operator::Indent,
                    _ => Operator::Outdent,
                };
                let place = lines.unwrap_or(here);
                let last = text.number_of(place.end);
                self.operates(operator, (place, true), hand);
                let text = hand.sheet.text();
                hand.at = text.first_letter(text.line_numbered(last));
                return Ok(());
            }
            _ => return Err(unknown()),
        };
        hand.asks.push(asks);
        Ok(())
    }

    fn swaps(&mut self, swap: &Swap, lines: Range<usize>, hand: &mut Hand<'_>) -> Result<(), News> {
        let text = hand.sheet.text();
        let (mut made, mut places, mut touched) = (Vec::new(), 0, 0);
        let mut last = None;
        let mut start = 0;
        for line in text.0[lines.clone()].split('\n') {
            let (new, count) = swap.over(line);
            if count > 0 {
                let of_its_last_line = new.rfind('\n').map_or(0, |end| end + 1);
                last = Some(lines.start + start + of_its_last_line);
                (places, touched) = (places + count, touched + 1);
            }
            start += new.len() + 1;
            made.push(new);
        }
        self.pattern = Some((swap.sought.clone(), false));
        let Some(last) = last else {
            return Err(News::NotFound(swap.sought.as_str().to_owned()));
        };
        hand.sheet.puts(lines, &made.join("\n"));
        hand.at = hand.sheet.text().first_letter(last);
        self.mode = Mode::Normal;
        if places > 1 {
            hand.asks.push(Ask::Tell(News::Replaced {
                places,
                lines: touched,
            }));
        }
        Ok(())
    }
}
