use std::collections::HashMap;

use super::text::{after_word, is_id, named, plain};
use super::{Line, Read, Unread};
use crate::model::{Diagram, Direction, Edge, Frame, Heads, Kind, Look, Node, Style};

const SHAPES: [(&str, &str, Look, Option<Kind>); 14] = [
    ("(((", ")))", Look::Round, None),
    ("([", "])", Look::Round, None),
    ("((", "))", Look::Round, None),
    ("[(", ")]", Look::Plain, Some(Kind::Database)),
    ("[[", "]]", Look::Plain, None),
    ("[/", "/]", Look::Plain, None),
    ("[\\", "\\]", Look::Plain, None),
    ("[/", "\\]", Look::Plain, None),
    ("[\\", "/]", Look::Plain, None),
    ("{{", "}}", Look::Plain, None),
    ("{", "}", Look::Choice, None),
    ("[", "]", Look::Plain, None),
    ("(", ")", Look::Round, None),
    (">", "]", Look::Plain, None),
];
const IGNORED: [&str; 6] = [
    "classDef",
    "class",
    "style",
    "linkStyle",
    "click",
    "direction",
];

pub(super) fn direction(word: &str) -> Option<Direction> {
    match word.trim().trim_end_matches(';').trim() {
        "TB" | "TD" | "BT" => Some(Direction::Down),
        "LR" | "RL" => Some(Direction::Right),
        _ => None,
    }
}

#[derive(Default)]
struct Reader {
    diagram: Diagram,
    nodes: HashMap<String, usize>,
    groups: HashMap<String, usize>,
    open: Vec<usize>,
    loose: Vec<(End, End, Tie)>,
}

type End = String;

#[derive(Clone, Default)]
struct Tie {
    label: String,
    dashed: bool,
    matters: bool,
    heads: Heads,
    is_hidden: bool,
}

pub(super) fn read(first: &str, lines: &[Line<'_>]) -> Read<Diagram> {
    let mut reader = Reader::default();
    reader.diagram.style = Style::Flow;
    reader.diagram.direction = direction(first);
    for line in lines {
        for statement in statements(line.text) {
            reader
                .statement(statement)
                .ok_or_else(|| Unread::at(line))?;
        }
    }
    reader.finish();
    Ok(reader.diagram)
}

fn statements(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut in_quotes, mut from) = (0i32, false, 0);
    for (at, letter) in line.char_indices() {
        match letter {
            '"' => in_quotes = !in_quotes,
            '[' | '(' | '{' if !in_quotes => depth += 1,
            ']' | ')' | '}' if !in_quotes => depth -= 1,
            ';' if !in_quotes && depth <= 0 => {
                parts.push(line[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    parts.push(line[from..].trim());
    parts.retain(|part| !part.is_empty());
    parts
}

impl Reader {
    fn statement(&mut self, text: &str) -> Option<()> {
        if let Some(name) = after_word(text, "subgraph") {
            return self.opened(name);
        }
        if text == "end" {
            return self.open.pop().map(|_| ());
        }
        if IGNORED.iter().any(|word| after_word(text, word).is_some()) {
            return Some(());
        }
        let (mut from, mut rest) = self.several(text)?;
        while !rest.is_empty() {
            let (tie, after) = tie(rest)?;
            let (to, after) = self.several(after)?;
            for one in &from {
                for other in &to {
                    self.loose.push((one.clone(), other.clone(), tie.clone()));
                }
            }
            (from, rest) = (to, after);
        }
        Some(())
    }

    fn opened(&mut self, text: &str) -> Option<()> {
        let (id, name) = match text.find(['[', '(']) {
            Some(at) if at > 0 => {
                let id = text[..at].trim();
                let inner = text[at..].trim_matches(|it| "[]()".contains(it));
                (id.to_owned(), plain(inner))
            }
            _ => (plain(text), plain(text)),
        };
        let group = self.diagram.groups.len();
        self.diagram.groups.push(Frame {
            name,
            parent: self.open.last().copied(),
        });
        self.groups.insert(id, group);
        self.open.push(group);
        Some(())
    }

    fn several<'a>(&mut self, text: &'a str) -> Option<(Vec<End>, &'a str)> {
        let mut ends = Vec::new();
        let mut rest = text;
        loop {
            let (end, after) = self.node(rest)?;
            ends.push(end);
            match after.strip_prefix('&') {
                Some(more) => rest = more.trim_start(),
                None => return Some((ends, after)),
            }
        }
    }

    fn node<'a>(&mut self, text: &'a str) -> Option<(End, &'a str)> {
        let mut end = 0;
        for (at, letter) in text.char_indices() {
            let next = text[at + letter.len_utf8()..].chars().next();
            let joins = "-.".contains(letter) && next.is_some_and(is_id) && at > 0;
            let is_link = letter == '-' && text[at..].starts_with("--");
            if is_id(letter) || (joins && !is_link) {
                end = at + letter.len_utf8();
            } else {
                break;
            }
        }
        if end == 0 {
            return None;
        }
        let (id, rest) = text.split_at(end);
        let (shape, rest) = shaped(rest)?;
        let rest = match rest.strip_prefix(":::") {
            Some(class) => class.trim_start_matches(|it| is_id(it) || it == '-'),
            None => rest,
        };
        if shape.is_none() && self.groups.contains_key(id) {
            return Some((id.to_owned(), rest.trim_start()));
        }
        let at = *self.nodes.entry(id.to_owned()).or_insert_with(|| {
            self.diagram.nodes.push(Node {
                name: id.to_owned(),
                ..Node::default()
            });
            self.diagram.nodes.len() - 1
        });
        let node = &mut self.diagram.nodes[at];
        if let Some((text, look, kind)) = shape {
            let (name, note) = named(&text);
            if !name.is_empty() {
                (node.name, node.note) = (name, note);
            }
            (node.look, node.kind) = (look, kind);
        }
        if let Some(group) = self.open.last() {
            node.group = Some(*group);
        }
        Some((id.to_owned(), rest.trim_start()))
    }

    fn finish(&mut self) {
        let groups = &self.groups;
        let nodes = &self.nodes;
        let diagram = &mut self.diagram;
        let member = |diagram: &Diagram, group: usize, first: bool| {
            let mut inside = (0..diagram.nodes.len())
                .filter(|node| within(diagram, diagram.nodes[*node].group, group));
            if first {
                inside.next()
            } else {
                inside.next_back()
            }
        };
        for (from, to, tie) in std::mem::take(&mut self.loose) {
            let find = |diagram: &Diagram, id: &str, first: bool| match nodes.get(id) {
                Some(node) => Some(*node),
                None => member(diagram, *groups.get(id)?, first),
            };
            let (from, to) = (find(diagram, &from, false), find(diagram, &to, true));
            let (Some(from), Some(to)) = (from, to) else {
                continue;
            };
            if tie.is_hidden {
                continue;
            }
            diagram.edges.push(Edge {
                from,
                to,
                label: tie.label,
                dashed: tie.dashed,
                heads: tie.heads,
                matters: tie.matters,
            });
        }
    }
}

fn within(diagram: &Diagram, mut at: Option<usize>, group: usize) -> bool {
    while let Some(own) = at {
        if own == group {
            return true;
        }
        at = diagram.groups[own].parent;
    }
    false
}

type Shaped = Option<(String, Look, Option<Kind>)>;

fn shaped(text: &str) -> Option<(Shaped, &str)> {
    if let Some(rest) = text.strip_prefix("@{") {
        let end = rest.find('}')?;
        let label =
            rest[..end]
                .split_once("label:")
                .map(|(_, label)| match super::text::quoted(label) {
                    Some((label, _)) => label.to_owned(),
                    None => label
                        .split(',')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_owned(),
                });
        let shape = &rest[..end];
        let look = if shape.contains("diam") || shape.contains("decision") {
            Look::Choice
        } else {
            Look::Plain
        };
        let is_base = shape.contains("cyl") || shape.contains("db");
        let kind = is_base.then_some(Kind::Database);
        return Some((
            Some((label.unwrap_or_default(), look, kind)),
            &rest[end + 1..],
        ));
    }
    let opens = SHAPES.iter().any(|(open, ..)| text.starts_with(open));
    if !opens {
        return Some((None, text));
    }
    for (open, close, look, kind) in SHAPES {
        let Some(rest) = text.strip_prefix(open) else {
            continue;
        };
        let end = match super::text::quoted(rest) {
            Some((inner, after)) if after.starts_with(close) => {
                let taken = after.as_ptr() as usize - rest.as_ptr() as usize;
                let words = inner.to_owned();
                return Some((Some((words, look, kind)), &rest[taken + close.len()..]));
            }
            _ => rest.find(close),
        };
        let Some(end) = end else {
            continue;
        };
        let words = rest[..end].to_owned();
        return Some((Some((words, look, kind)), &rest[end + close.len()..]));
    }
    None
}

fn tie(text: &str) -> Option<(Tie, &str)> {
    let text = match text.find('@') {
        Some(at) if at > 0 && text[..at].chars().all(is_id) => &text[at + 1..],
        _ => text,
    };
    let mut tie = Tie {
        heads: Heads::Neither,
        ..Tie::default()
    };
    let starts = text.starts_with(['<', 'x', 'o']) && text[1..].starts_with(['-', '=']);
    let mut rest = if starts { &text[1..] } else { text };
    if rest.starts_with("~~~") {
        tie.is_hidden = true;
        return Some((tie, rest.trim_start_matches('~').trim_start()));
    }
    let shaft = |text: &str| text.len() - text.trim_start_matches(['-', '=', '.']).len();
    let long = shaft(rest);
    if long < 2 {
        return None;
    }
    let mark = &rest[..long];
    tie.dashed = mark.contains('.');
    tie.matters = mark.starts_with('=');
    rest = &rest[long..];
    let mut ends = head(&mut rest);
    let is_whole = ends || long >= 3 && !mark.ends_with('.') || mark.ends_with(".-");
    if !is_whole {
        let close = ["--", "==", ".-"]
            .iter()
            .filter_map(|close| rest.find(close))
            .min()?;
        tie.label = plain(&rest[..close]);
        rest = &rest[close..];
        rest = &rest[shaft(rest)..];
        ends = head(&mut rest);
    }
    rest = rest.trim_start();
    if let Some(label) = rest.strip_prefix('|') {
        let end = label.find('|')?;
        tie.label = plain(&label[..end]);
        rest = label[end + 1..].trim_start();
    }
    tie.heads = match (starts, ends) {
        (true, true) => Heads::Both,
        (true, false) => Heads::Start,
        (false, true) => Heads::End,
        (false, false) => Heads::Neither,
    };
    Some((tie, rest))
}

fn head(rest: &mut &str) -> bool {
    if let Some(after) = rest.strip_prefix('>') {
        *rest = after;
        return true;
    }
    for mark in ['x', 'o'] {
        if let Some(after) = rest.strip_prefix(mark)
            && (after.is_empty() || after.starts_with([' ', '|']))
        {
            *rest = after;
            return true;
        }
    }
    false
}
