use std::ops::Range;

use serde::Serialize as _;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Map, Value};

use super::{HOOKS, STATUS_LINE, is_our_command};

const TWO_SPACES: &str = "  ";

struct Part {
    name: Option<String>,
    span: Range<usize>,
    value: Node,
}

struct Node {
    span: Range<usize>,
    is_a_list: bool,
    parts: Vec<Part>,
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

pub(super) fn without_ours(
    text: &str,
    line_is_ours: bool,
    wanted: &Map<String, Value>,
) -> Option<String> {
    let whole = read(text)?;
    let mut cuts = Vec::new();
    let is_gone = |part: &Part| match part.name.as_deref() {
        Some(HOOKS) => !part.value.is_a_list && !keeps_an_event(text, &part.value, &mut cuts),
        Some(STATUS_LINE) => line_is_ours,
        _ => false,
    };
    let gone: Vec<bool> = whole.parts.iter().map(is_gone).collect();
    cuts.extend(whole.cuts(&gone));
    is_it(cut(text, cuts), wanted)
}

pub(super) fn with_ours(
    text: &str,
    groups: &[(String, Value)],
    wanted: &Map<String, Value>,
) -> Option<String> {
    let whole = read(text)?;
    if whole.parts.is_empty() {
        return None;
    }
    let unit = whole.unit(text);
    let hooks = whole.parts.iter().rfind(|part| part.is_named(HOOKS));
    let mut told: Vec<(&str, Vec<&Value>)> = Vec::new();
    for (event, group) in groups {
        match told.iter_mut().find(|(known, _)| known == event) {
            Some((_, groups)) => groups.push(group),
            None => told.push((event, vec![group])),
        }
    }
    let mut puts = Vec::new();
    match hooks {
        Some(hooks) => {
            let mut new = Vec::new();
            for (event, groups) in told {
                let known = hooks.value.parts.iter();
                match known.rev().find(|part| part.is_named(event)) {
                    Some(known) => {
                        let groups = groups.into_iter().map(|group| (None, group.clone()));
                        puts.push(known.value.adds(text, &groups.collect::<Vec<_>>(), &unit)?);
                    }
                    None => new.push((Some(event), Value::from_iter(groups.into_iter().cloned()))),
                }
            }
            if !new.is_empty() {
                puts.push(hooks.value.adds(text, &new, &unit)?);
            }
        }
        None => {
            let ours = told.into_iter().map(|(event, groups)| {
                let groups = Value::from_iter(groups.into_iter().cloned());
                (event.to_owned(), groups)
            });
            let ours = Value::Object(ours.collect());
            puts.push(whole.adds(text, &[(Some(HOOKS), ours)], &unit)?);
        }
    }
    puts.sort_by_key(|(at, _)| *at);
    let mut full = text.to_owned();
    for (at, more) in puts.into_iter().rev() {
        full.insert_str(at, &more);
    }
    is_it(full, wanted)
}

fn is_it(text: String, wanted: &Map<String, Value>) -> Option<String> {
    let read: Map<String, Value> = serde_json::from_str(&text).ok()?;
    (read == *wanted).then_some(text)
}

fn keeps_an_event(text: &str, hooks: &Node, cuts: &mut Vec<Range<usize>>) -> bool {
    let events = hooks.parts.iter();
    let gone: Vec<bool> = events
        .map(|event| event.value.is_a_list && !keeps_a_group(text, &event.value, cuts))
        .collect();
    cuts.extend(hooks.cuts(&gone));
    gone.contains(&false)
}

fn keeps_a_group(text: &str, groups: &Node, cuts: &mut Vec<Range<usize>>) -> bool {
    let mut gone = Vec::new();
    for group in &groups.parts {
        let handlers = group.value.parts.iter().rfind(|part| part.is_named(HOOKS));
        let handlers = handlers.filter(|handlers| handlers.value.is_a_list);
        let Some(handlers) = handlers.map(|handlers| &handlers.value) else {
            gone.push(false);
            continue;
        };
        let is_ours = |handler: &Part| {
            let handler = serde_json::from_str::<Value>(&text[handler.span.clone()]);
            handler.is_ok_and(|handler| is_our_command(&handler))
        };
        let ours: Vec<bool> = handlers.parts.iter().map(is_ours).collect();
        cuts.extend(handlers.cuts(&ours));
        gone.push(!ours.contains(&false));
    }
    cuts.extend(groups.cuts(&gone));
    gone.contains(&false)
}

fn cut(text: &str, mut cuts: Vec<Range<usize>>) -> String {
    cuts.sort_by_key(|cut| (cut.start, cut.end));
    let (mut left, mut at) = (String::with_capacity(text.len()), 0);
    for cut in cuts {
        if cut.start > at {
            left.push_str(&text[at..cut.start]);
        }
        at = at.max(cut.end);
    }
    left.push_str(&text[at..]);
    left
}

impl Part {
    fn is_named(&self, name: &str) -> bool {
        self.name.as_deref() == Some(name)
    }
}

impl Node {
    fn cuts(&self, gone: &[bool]) -> Vec<Range<usize>> {
        if !gone.contains(&true) {
            return Vec::new();
        }
        if !gone.contains(&false) {
            let whole = self.span.start + 1..self.span.end - 1;
            return Vec::from([whole]);
        }
        let mut cuts = Vec::new();
        let mut has_one_before = false;
        for (at, part) in self.parts.iter().enumerate() {
            match (gone[at], has_one_before) {
                (false, _) => has_one_before = true,
                (true, true) => cuts.push(self.parts[at - 1].span.end..part.span.end),
                (true, false) => cuts.push(part.span.start..self.parts[at + 1].span.start),
            }
        }
        cuts
    }

    fn room_before_its_last(&self, text: &str) -> Option<String> {
        let last = self.parts.last()?;
        let before = &text[self.span.start + 1..last.span.start];
        let room = &before[before.rfind('\n')? + 1..];
        room.chars()
            .all(char::is_whitespace)
            .then(|| room.to_owned())
    }

    fn unit(&self, text: &str) -> String {
        let room = self.room_before_its_last(text);
        room.filter(|room| !room.is_empty())
            .unwrap_or_else(|| TWO_SPACES.to_owned())
    }

    fn adds(
        &self,
        text: &str,
        more: &[(Option<&str>, Value)],
        unit: &str,
    ) -> Option<(usize, String)> {
        let room = self.room_before_its_last(text);
        let mut told = String::new();
        for (name, value) in more {
            match (&room, self.parts.is_empty() && told.is_empty()) {
                (_, true) => {}
                (Some(room), false) => told.push_str(&format!(",\n{room}")),
                (None, false) => told.push_str(", "),
            }
            if let Some(name) = name {
                told.push_str(&serde_json::to_string(name).ok()?);
                told.push_str(": ");
            }
            told.push_str(&match &room {
                Some(room) => laid_out(value, unit)?.replace('\n', &format!("\n{room}")),
                None => value.to_string(),
            });
        }
        if text.contains("\r\n") {
            told = told.replace('\n', "\r\n");
        }
        let last = self.parts.last().map(|last| last.span.end);
        Some((last.unwrap_or(self.span.start + 1), told))
    }
}

fn laid_out(value: &Value, unit: &str) -> Option<String> {
    let mut told = Vec::new();
    let formatter = PrettyFormatter::with_indent(unit.as_bytes());
    let mut writer = Serializer::with_formatter(&mut told, formatter);
    value.serialize(&mut writer).ok()?;
    String::from_utf8(told).ok()
}

fn read(text: &str) -> Option<Node> {
    serde_json::from_str::<Map<String, Value>>(text).ok()?;
    let mut reader = Reader { text, at: 0 };
    reader.passes_the_room();
    reader.node()
}

impl Reader<'_> {
    fn next(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn passes_the_room(&mut self) {
        while self.next().is_some_and(|it| it.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn node(&mut self) -> Option<Node> {
        let start = self.at;
        let mut parts = Vec::new();
        let is_a_list = match self.next()? {
            b'{' => false,
            b'[' => true,
            b'"' => {
                self.word()?;
                return Some(self.since(start, false, parts));
            }
            _ => {
                let ends = |it: u8| it.is_ascii_whitespace() || matches!(it, b',' | b']' | b'}');
                while self.next().is_some_and(|it| !ends(it)) {
                    self.at += 1;
                }
                return Some(self.since(start, false, parts));
            }
        };
        self.at += 1;
        loop {
            self.passes_the_room();
            match self.next()? {
                b'}' | b']' => break,
                b',' => self.at += 1,
                _ => parts.push(self.part(is_a_list)?),
            }
        }
        self.at += 1;
        Some(self.since(start, is_a_list, parts))
    }

    fn part(&mut self, is_of_a_list: bool) -> Option<Part> {
        let start = self.at;
        let mut name = None;
        if !is_of_a_list {
            name = Some(self.word()?);
            self.passes_the_room();
            self.at += usize::from(self.next()? == b':');
            self.passes_the_room();
        }
        let value = self.node()?;
        Some(Part {
            name,
            span: start..self.at,
            value,
        })
    }

    fn word(&mut self) -> Option<String> {
        let start = self.at;
        self.at += 1;
        while self.next()? != b'"' {
            self.at += 1 + usize::from(self.next() == Some(b'\\'));
        }
        self.at += 1;
        serde_json::from_str(self.text.get(start..self.at)?).ok()
    }

    fn since(&self, start: usize, is_a_list: bool, parts: Vec<Part>) -> Node {
        Node {
            span: start..self.at,
            is_a_list,
            parts,
        }
    }
}
