use std::mem;

use ade_vim::{Ask, Did, Key, Mode, View, Vim};

const NAMED: [(&str, Key); 13] = [
    ("Esc", Key::Esc),
    ("CR", Key::Enter),
    ("Enter", Key::Enter),
    ("BS", Key::Back),
    ("Del", Key::Delete),
    ("Left", Key::Left),
    ("Right", Key::Right),
    ("Up", Key::Up),
    ("Down", Key::Down),
    ("Home", Key::Home),
    ("End", Key::End),
    ("Space", Key::Letter(' ')),
    ("lt", Key::Letter('<')),
];

fn named(name: &str) -> Option<Key> {
    if let Some(letter) = name.strip_prefix("C-") {
        return letter.chars().next().map(Key::Ctrl);
    }
    let mut known = NAMED.iter();
    known.find(|(word, _)| *word == name).map(|(_, key)| *key)
}

pub fn keys(written: &str) -> Vec<Key> {
    let mut keys = Vec::new();
    let mut rest = written;
    while let Some(first) = rest.chars().next() {
        let named = rest.strip_prefix('<').and_then(|after| {
            let (name, after) = after.split_once('>')?;
            Some((named(name)?, after))
        });
        if let Some((key, after)) = named {
            keys.push(key);
            rest = after;
        } else {
            keys.push(Key::Letter(first));
            rest = &rest[first.len_utf8()..];
        }
    }
    keys
}

pub struct Desk {
    pub vim: Vim,
    pub text: String,
    pub cursor: usize,
    pub clipboard: Option<String>,
    pub asked: Vec<Ask>,
    before: Vec<(String, usize)>,
    after: Vec<(String, usize)>,
    is_one_step: bool,
}

fn indent_of(text: &str, at: usize) -> String {
    let start = text[..at].rfind('\n').map_or(0, |line| line + 1);
    let line = &text[start..at];
    line.chars().take_while(|letter| *letter == ' ').collect()
}

impl Desk {
    pub fn new(shown: &str) -> Self {
        let cursor = shown.find('|').unwrap();
        Self {
            vim: Vim::default(),
            text: shown.replacen('|', "", 1),
            cursor,
            clipboard: None,
            asked: Vec::new(),
            before: Vec::new(),
            after: Vec::new(),
            is_one_step: false,
        }
    }

    pub fn shown(&self) -> String {
        let (before, after) = self.text.split_at(self.cursor);
        format!("{before}|{after}")
    }

    fn writes(&mut self, key: Key) {
        let new = match key {
            Key::Letter(letter) => letter.to_string(),
            Key::Enter => format!("\n{}", indent_of(&self.text, self.cursor)),
            Key::Back => {
                if let Some(before) = self.text[..self.cursor].chars().next_back() {
                    self.cursor -= before.len_utf8();
                    self.text.remove(self.cursor);
                }
                return;
            }
            _ => return,
        };
        self.text.insert_str(self.cursor, &new);
        self.cursor += new.len();
    }

    fn walks(&mut self, times: usize, is_back: bool) {
        for _ in 0..times {
            let known = match is_back {
                true => self.before.pop(),
                false => self.after.pop(),
            };
            let Some((text, cursor)) = known else {
                return;
            };
            let now = (mem::replace(&mut self.text, text), self.cursor);
            match is_back {
                true => self.after.push(now),
                false => self.before.push(now),
            }
            self.cursor = cursor;
        }
    }

    pub fn presses(&mut self, keys: &str) -> Did {
        let mut last = Did::default();
        for key in self::keys(keys) {
            let view = View {
                text: &self.text,
                cursor: self.cursor,
                half_a_page: 10,
                indent: "  ",
                clipboard: self.clipboard.as_deref(),
            };
            let was_typing = self.vim.mode() == Mode::Insert;
            let did = self.vim.takes(key, &view);
            if !did.is_taken {
                if !mem::replace(&mut self.is_one_step, true) {
                    self.before.push((self.text.clone(), self.cursor));
                    self.after.clear();
                }
                self.writes(key);
                continue;
            }
            if let Some((place, new)) = did.edit.clone() {
                if !was_typing {
                    self.before.push((self.text.clone(), self.cursor));
                    self.after.clear();
                }
                self.text.replace_range(place, &new);
            }
            self.is_one_step = did.edit.is_some() && self.vim.mode() == Mode::Insert;
            self.cursor = did.cursor;
            for ask in &did.asks {
                match ask {
                    Ask::Undo(times) => self.walks(*times, true),
                    Ask::Redo(times) => self.walks(*times, false),
                    Ask::Copy(text) => self.clipboard = Some(text.clone()),
                    _ => {}
                }
            }
            self.asked.extend(did.asks.iter().cloned());
            last = did;
        }
        last
    }
}
